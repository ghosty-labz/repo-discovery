//! Reading a `package.json` for a name and a deployable verdict.
//!
//! Only manifest-declared signals are read here. Whether the package is a Next.js app or an
//! Express API is a Framework Detector's question (ADR-0002), and answering it from a dependency
//! list would put framework knowledge in the host.

use std::path::Path;

use rd_model::{Claim, Confidence, Diagnostic, Evidence, Manifest, Project, RepositoryId, Scan};
use serde_json::Value;

use crate::project::assemble;
use crate::text::line_of;
use crate::walk::parent_of;

pub(crate) fn project(
    repository: &RepositoryId,
    root: &Path,
    relative_path: &str,
    diagnostics: &mut Vec<Diagnostic>,
) -> Project {
    let fallback_name = directory_name(relative_path, repository);

    let (name, deployable) = match std::fs::read_to_string(root.join(relative_path)) {
        Ok(text) => match serde_json::from_str::<Value>(&text) {
            Ok(manifest) => {
                let name = manifest
                    .get("name")
                    .and_then(Value::as_str)
                    .filter(|name| !name.is_empty())
                    .map(str::to_string)
                    .unwrap_or(fallback_name);
                (
                    name,
                    Scan::scanned(deployable_claim(&manifest, &text, relative_path)),
                )
            }
            Err(err) => {
                diagnostics.push(Diagnostic::file_warning(
                    relative_path,
                    format!("package manifest is not valid JSON: {err}"),
                ));
                (
                    fallback_name,
                    Scan::failed(format!("unparseable package.json: {err}")),
                )
            }
        },
        Err(err) => {
            diagnostics.push(Diagnostic::file_warning(
                relative_path,
                format!("package manifest could not be read: {err}"),
            ));
            (
                fallback_name,
                Scan::failed(format!("unreadable package.json: {err}")),
            )
        }
    };

    assemble(
        repository,
        relative_path,
        name,
        Manifest::PackageJson,
        deployable,
    )
}

fn deployable_claim(manifest: &Value, text: &str, path: &str) -> Claim<bool> {
    if manifest.get("bin").is_some() {
        return claim(
            true,
            Confidence::High,
            text,
            path,
            "\"bin\"",
            "node.bin-entry",
        );
    }

    if manifest
        .get("scripts")
        .and_then(|scripts| scripts.get("start"))
        .is_some()
    {
        return claim(
            true,
            Confidence::High,
            text,
            path,
            "\"start\"",
            "node.start-script",
        );
    }

    if manifest.get("workspaces").is_some() {
        // The root of a workspace declares the members; it is not itself shipped.
        return claim(
            false,
            Confidence::High,
            text,
            path,
            "\"workspaces\"",
            "node.workspace-root",
        );
    }

    // No declared way to start it. Medium, not High: a package deployed by a Dockerfile CMD or a
    // pipeline step says nothing about it here, and M2's marker rules are what will catch that.
    claim(
        false,
        Confidence::Medium,
        text,
        path,
        "\"name\"",
        "node.no-start-script",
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

/// What to call a package whose manifest does not name itself: the directory it sits in, or the
/// repository's own name when it sits at the root.
fn directory_name(relative_path: &str, repository: &RepositoryId) -> String {
    let directory = parent_of(relative_path);
    match directory.rsplit('/').next() {
        Some(name) if !name.is_empty() => name.to_string(),
        _ => repository
            .value()
            .rsplit(['/', ':'])
            .next()
            .unwrap_or("unnamed")
            .to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::deployable_claim;
    use rd_model::Confidence;
    use serde_json::json;

    fn verdict(manifest: serde_json::Value) -> (bool, Confidence, String) {
        let text = serde_json::to_string_pretty(&manifest).unwrap();
        let claim = deployable_claim(&manifest, &text, "package.json");
        (
            claim.value,
            claim.confidence,
            claim.evidence[0].rule.clone(),
        )
    }

    #[test]
    fn a_start_script_deploys() {
        let (value, _, rule) = verdict(json!({"name": "api", "scripts": {"start": "node ."}}));
        assert!(value);
        assert_eq!(rule, "node.start-script");
    }

    #[test]
    fn a_library_does_not() {
        let (value, confidence, rule) = verdict(json!({"name": "utils", "main": "index.js"}));
        assert!(!value);
        assert_eq!(confidence, Confidence::Medium);
        assert_eq!(rule, "node.no-start-script");
    }

    #[test]
    fn a_workspace_root_does_not() {
        let (value, _, rule) = verdict(json!({"private": true, "workspaces": ["packages/*"]}));
        assert!(!value);
        assert_eq!(rule, "node.workspace-root");
    }
}
