//! Reading a `.csproj` for the two things M1 needs from it: a name, and whether it deploys.

use std::path::Path;

use quick_xml::Reader;
use quick_xml::events::Event;
use rd_model::{Claim, Confidence, Diagnostic, Evidence, Manifest, Project, RepositoryId, Scan};

use crate::project::assemble;
use crate::text::line_of;

/// Legacy `ProjectTypeGuids` that mean "this is a web application", across the ASP.NET versions
/// that used them. Present only in non-SDK projects, which is exactly the population that has no
/// `Sdk` attribute to read.
const WEB_PROJECT_TYPE_GUIDS: &[&str] = &[
    "349c5851-65df-11da-9384-00065b846f21", // Web Application
    "603c0e0b-db56-11dc-be95-000d561079b0", // ASP.NET MVC 1
    "f85e285d-a4e0-4152-9332-ab1d724d3325", // ASP.NET MVC 2
    "e53f8fea-eae0-44a6-8774-ffd645390401", // ASP.NET MVC 3
    "e3e379df-f4c6-4180-9b81-6769533abe47", // ASP.NET MVC 4
];

pub(crate) fn project(
    repository: &RepositoryId,
    root: &Path,
    relative_path: &str,
    diagnostics: &mut Vec<Diagnostic>,
) -> Project {
    // The file stem, whatever case the extension was written in: `Billing.Api.csproj` is the
    // Billing.Api project.
    let file = relative_path.rsplit('/').next().unwrap_or(relative_path);
    let name = file
        .rsplit_once('.')
        .map(|(stem, _)| stem)
        .unwrap_or(file)
        .to_string();

    let deployable = match std::fs::read_to_string(root.join(relative_path)) {
        Ok(text) => match Facts::read(&text) {
            Ok(facts) => Scan::scanned(deployable_claim(&facts, &text, relative_path)),
            Err(err) => {
                diagnostics.push(Diagnostic::file_warning(
                    relative_path,
                    format!("project file is not well-formed XML: {err}"),
                ));
                Scan::failed(format!("unparseable .csproj: {err}"))
            }
        },
        Err(err) => {
            diagnostics.push(Diagnostic::file_warning(
                relative_path,
                format!("project file could not be read: {err}"),
            ));
            Scan::failed(format!("unreadable .csproj: {err}"))
        }
    };

    assemble(
        repository,
        relative_path,
        name,
        Manifest::Csproj,
        deployable,
    )
}

/// The handful of `.csproj` values the deployable rules read.
#[derive(Default)]
struct Facts {
    /// The `Sdk` attribute of the root element; absent on legacy projects.
    sdk: Option<String>,
    output_type: Option<String>,
    project_type_guids: Option<String>,
}

impl Facts {
    fn read(text: &str) -> Result<Facts, quick_xml::Error> {
        let mut reader = Reader::from_str(text);
        let mut facts = Facts::default();
        let mut capturing: Option<&'static str> = None;

        loop {
            match reader.read_event()? {
                Event::Eof => break,
                Event::Start(start) => {
                    let local = start.local_name();
                    let local = String::from_utf8_lossy(local.as_ref()).into_owned();
                    if local == "Project" && facts.sdk.is_none() {
                        facts.sdk = start.try_get_attribute("Sdk")?.map(|attribute| {
                            String::from_utf8_lossy(attribute.value.as_ref()).into_owned()
                        });
                    }
                    capturing = match local.as_str() {
                        // First writer wins: MSBuild's last-one-wins semantics need conditions we
                        // do not evaluate, and the first declaration is the one a reader sees.
                        "OutputType" if facts.output_type.is_none() => Some("OutputType"),
                        "ProjectTypeGuids" if facts.project_type_guids.is_none() => {
                            Some("ProjectTypeGuids")
                        }
                        _ => None,
                    };
                }
                Event::Text(text) if capturing.is_some() => {
                    let value = text.decode()?.trim().to_string();
                    match capturing {
                        Some("OutputType") => facts.output_type = Some(value),
                        Some("ProjectTypeGuids") => facts.project_type_guids = Some(value),
                        _ => {}
                    }
                }
                Event::End(_) => capturing = None,
                _ => {}
            }
        }

        Ok(facts)
    }
}

/// The rules, in the order they are tried. Each names itself in its Evidence so that a reader who
/// disagrees with the verdict can find the rule that produced it.
fn deployable_claim(facts: &Facts, text: &str, path: &str) -> Claim<bool> {
    if let Some(sdk) = &facts.sdk {
        if sdk.eq_ignore_ascii_case("Microsoft.NET.Sdk.Web") {
            return claim(true, Confidence::Certain, text, path, sdk, "dotnet.sdk-web");
        }
        if sdk.eq_ignore_ascii_case("Microsoft.NET.Sdk.Worker") {
            return claim(
                true,
                Confidence::Certain,
                text,
                path,
                sdk,
                "dotnet.sdk-worker",
            );
        }
    }

    if let Some(output_type) = &facts.output_type
        && (output_type.eq_ignore_ascii_case("Exe") || output_type.eq_ignore_ascii_case("WinExe"))
    {
        return claim(
            true,
            Confidence::Certain,
            text,
            path,
            "<OutputType>",
            "dotnet.output-type-exe",
        );
    }

    // Before OutputType=Library, deliberately: a legacy ASP.NET web application declares itself a
    // library and is deployed all the same. The GUID is the more specific signal.
    if let Some(guids) = &facts.project_type_guids {
        let lowered = guids.to_ascii_lowercase();
        if WEB_PROJECT_TYPE_GUIDS
            .iter()
            .any(|guid| lowered.contains(guid))
        {
            return claim(
                true,
                Confidence::High,
                text,
                path,
                "<ProjectTypeGuids>",
                "dotnet.project-type-guid-web",
            );
        }
    }

    if let Some(output_type) = &facts.output_type
        && output_type.eq_ignore_ascii_case("Library")
    {
        return claim(
            false,
            Confidence::Certain,
            text,
            path,
            "<OutputType>",
            "dotnet.output-type-library",
        );
    }

    if facts.sdk.is_some() {
        // An SDK-style project with no OutputType builds a library; that is the SDK's default,
        // not our inference.
        return claim(
            false,
            Confidence::High,
            text,
            path,
            "Sdk=",
            "dotnet.sdk-library-default",
        );
    }

    // Legacy, no OutputType, no web GUID. Almost certainly a class library, but a legacy project
    // can put OutputType behind a condition we do not evaluate.
    claim(
        false,
        Confidence::Medium,
        text,
        path,
        "<Project",
        "dotnet.no-executable-marker",
    )
}

fn claim(
    value: bool,
    confidence: Confidence,
    text: &str,
    path: &str,
    needle: &str,
    rule: &str,
) -> Claim<bool> {
    let evidence = match line_of(text, needle) {
        Some(line) => Evidence::at_line(path, line, rule),
        None => Evidence::whole_file(path, rule),
    };
    Claim::new(value, confidence, vec![evidence])
}

#[cfg(test)]
mod tests {
    use super::{Facts, deployable_claim};
    use rd_model::Confidence;

    fn verdict(xml: &str) -> (bool, Confidence, String) {
        let facts = Facts::read(xml).expect("well-formed");
        let claim = deployable_claim(&facts, xml, "Some.csproj");
        (
            claim.value,
            claim.confidence,
            claim.evidence[0].rule.clone(),
        )
    }

    #[test]
    fn web_sdk_deploys() {
        let (value, confidence, rule) =
            verdict(r#"<Project Sdk="Microsoft.NET.Sdk.Web"></Project>"#);
        assert!(value);
        assert_eq!(confidence, Confidence::Certain);
        assert_eq!(rule, "dotnet.sdk-web");
    }

    #[test]
    fn console_app_deploys() {
        let (value, _, rule) = verdict(
            r#"<Project Sdk="Microsoft.NET.Sdk"><PropertyGroup><OutputType>Exe</OutputType></PropertyGroup></Project>"#,
        );
        assert!(value);
        assert_eq!(rule, "dotnet.output-type-exe");
    }

    #[test]
    fn sdk_style_default_is_a_library() {
        let (value, confidence, rule) = verdict(r#"<Project Sdk="Microsoft.NET.Sdk"></Project>"#);
        assert!(!value);
        assert_eq!(confidence, Confidence::High);
        assert_eq!(rule, "dotnet.sdk-library-default");
    }

    #[test]
    fn legacy_web_application_deploys_on_its_project_type_guid() {
        let (value, confidence, rule) = verdict(
            r#"<Project ToolsVersion="4.0" xmlns="http://schemas.microsoft.com/developer/msbuild/2003">
                 <PropertyGroup>
                   <OutputType>Library</OutputType>
                   <ProjectTypeGuids>{E3E379DF-F4C6-4180-9B81-6769533ABE47};{349C5851-65DF-11DA-9384-00065B846F21};{FAE04EC0-301F-11D3-BF4B-00C04F79EFBC}</ProjectTypeGuids>
                 </PropertyGroup>
               </Project>"#,
        );
        assert!(
            value,
            "a web application is deployable despite OutputType=Library"
        );
        assert_eq!(confidence, Confidence::High);
        assert_eq!(rule, "dotnet.project-type-guid-web");
    }

    #[test]
    fn legacy_class_library_does_not_deploy() {
        let (value, _, rule) = verdict(
            r#"<Project ToolsVersion="4.0" xmlns="http://schemas.microsoft.com/developer/msbuild/2003">
                 <PropertyGroup><OutputType>Library</OutputType></PropertyGroup>
               </Project>"#,
        );
        assert!(!value);
        assert_eq!(rule, "dotnet.output-type-library");
    }
}
