//! `rd analyze` end to end, against a fixture repository copied somewhere with no git remote —
//! which is both hermetic and the local-only identity case worth testing.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::Value;

struct Run {
    document: Value,
    stderr: String,
    success: bool,
}

#[test]
fn the_document_validates_against_the_published_schema() {
    let run = analyze_fixture();
    let schema: Value = serde_json::from_str(
        &std::fs::read_to_string(
            repository_root().join("docs/schema/analysis-document-0.1.0.json"),
        )
        .expect("the published schema is checked in"),
    )
    .expect("the published schema is JSON");

    let validator = jsonschema::validator_for(&schema).expect("the published schema compiles");
    let errors: Vec<String> = validator
        .iter_errors(&run.document)
        .map(|error| format!("{} at {}", error, error.instance_path()))
        .collect();
    assert!(
        errors.is_empty(),
        "document is not schema-valid:\n{}",
        errors.join("\n")
    );
}

#[test]
fn every_manifest_becomes_a_project_and_nothing_else_does() {
    let run = analyze_fixture();
    assert_eq!(
        project_keys(&run.document),
        vec![
            "broken/broken.csproj",
            "broken/package.json",
            "src/Billing.Api/Billing.Api.csproj",
            "src/Billing.Domain/Billing.Domain.csproj",
            "src/Billing.Legacy.Web/Billing.Legacy.Web.csproj",
            "src/Billing.Worker/Billing.Worker.csproj",
            "web/apps/portal/package.json",
            "web/package.json",
            "web/packages/ui/package.json",
        ],
        "build output and node_modules must not contribute Projects"
    );
}

#[test]
fn deployables_are_told_apart_from_libraries() {
    let run = analyze_fixture();

    for (key, expected, rule) in [
        ("src/Billing.Api/Billing.Api.csproj", true, "dotnet.sdk-web"),
        (
            "src/Billing.Worker/Billing.Worker.csproj",
            true,
            "dotnet.output-type-exe",
        ),
        (
            "src/Billing.Legacy.Web/Billing.Legacy.Web.csproj",
            true,
            "dotnet.project-type-guid-web",
        ),
        (
            "src/Billing.Domain/Billing.Domain.csproj",
            false,
            "dotnet.sdk-library-default",
        ),
        ("web/apps/portal/package.json", true, "node.start-script"),
        ("web/package.json", false, "node.workspace-root"),
        (
            "web/packages/ui/package.json",
            false,
            "node.no-start-script",
        ),
    ] {
        let deployable = &project(&run.document, key)["deployable"];
        assert_eq!(deployable["status"], "scanned", "{key}");
        assert_eq!(deployable["value"]["value"], expected, "{key}");
        assert_eq!(deployable["value"]["evidence"][0]["rule"], rule, "{key}");
        assert_eq!(
            deployable["value"]["evidence"][0]["file"], key,
            "evidence points at the manifest that produced the claim"
        );
    }
}

#[test]
fn a_project_is_named_by_its_manifest() {
    let run = analyze_fixture();
    assert_eq!(
        project(&run.document, "src/Billing.Api/Billing.Api.csproj")["name"],
        "Billing.Api"
    );
    assert_eq!(
        project(&run.document, "web/apps/portal/package.json")["name"],
        "@billing/portal"
    );
}

#[test]
fn unreadable_manifests_are_recorded_without_failing_the_run() {
    let run = analyze_fixture();
    assert!(run.success, "source-level problems exit zero (ADR-0005)");

    for key in ["broken/broken.csproj", "broken/package.json"] {
        let deployable = &project(&run.document, key)["deployable"];
        assert_eq!(
            deployable["status"], "failed",
            "{key}: a manifest we could not read must not read as 'library'"
        );
        assert!(
            deployable["reason"].as_str().is_some_and(|r| !r.is_empty()),
            "{key}"
        );
    }

    let diagnostics = run.document["diagnostics"].as_array().unwrap();
    for key in ["broken/broken.csproj", "broken/package.json"] {
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic["subject"]["path"] == key),
            "{key} should have a diagnostic"
        );
    }
    assert!(
        run.stderr.contains("broken/broken.csproj"),
        "diagnostics go to stderr"
    );
}

#[test]
fn nothing_beyond_projects_is_claimed_to_have_been_scanned() {
    let run = analyze_fixture();
    assert_eq!(run.document["depth"], "survey");
    assert_eq!(run.document["source"], "local_working_copy");
    assert_eq!(run.document["profile"]["status"], "not_scanned");

    let project = project(&run.document, "src/Billing.Api/Billing.Api.csproj");
    for category in [
        "entry_points",
        "resources",
        "package_dependencies",
        "code_size",
    ] {
        assert_eq!(project[category]["status"], "not_scanned", "{category}");
    }
}

#[test]
fn a_working_copy_with_no_remote_gets_a_local_only_id() {
    let run = analyze_fixture();
    let repository = &run.document["repository"];
    assert_eq!(repository["kind"], "local_only");
    assert_eq!(repository["value"], "local-only:sample-repo");
    assert_eq!(repository["reason"], "no git remote");
    assert!(
        run.stderr.contains("local-only Repository ID"),
        "a caller piping stdout elsewhere still learns the identity is not canonical"
    );
}

#[test]
fn an_unreadable_path_is_a_tool_failure() {
    let output = Command::new(env!("CARGO_BIN_EXE_rd"))
        .args(["analyze", "/no/such/path"])
        .output()
        .expect("rd runs");
    assert!(
        !output.status.success(),
        "a bad path is not a partial result"
    );
    assert!(String::from_utf8_lossy(&output.stderr).contains("/no/such/path"));
}

fn analyze_fixture() -> Run {
    let copy = TempCopy::of(&repository_root().join("crates/rd-cli/tests/fixtures/sample-repo"));
    let output = Command::new(env!("CARGO_BIN_EXE_rd"))
        .arg("analyze")
        .arg(&copy.path)
        .output()
        .expect("rd runs");

    Run {
        document: serde_json::from_slice(&output.stdout).expect("stdout is one JSON document"),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        success: output.status.success(),
    }
}

fn project_keys(document: &Value) -> Vec<String> {
    projects(document)
        .iter()
        .map(|project| project["key"].as_str().unwrap().to_string())
        .collect()
}

fn project<'a>(document: &'a Value, key: &str) -> &'a Value {
    projects(document)
        .iter()
        .find(|project| project["key"] == key)
        .unwrap_or_else(|| panic!("no Project for {key}"))
}

fn projects(document: &Value) -> &Vec<Value> {
    assert_eq!(document["projects"]["status"], "scanned");
    document["projects"]["value"].as_array().unwrap()
}

fn repository_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("the repository root exists")
}

/// The fixture is copied out of this repository before being analysed, so that the working copy
/// under test has no git remote of its own and the run does not pick up repo-discovery's.
struct TempCopy {
    path: PathBuf,
}

impl TempCopy {
    fn of(source: &Path) -> TempCopy {
        static COUNTER: AtomicU32 = AtomicU32::new(0);
        let unique = format!(
            "rd-analyze-test-{}-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos(),
            COUNTER.fetch_add(1, Ordering::Relaxed)
        );
        let path = std::env::temp_dir().join(unique).join(
            source
                .file_name()
                .expect("the fixture directory has a name"),
        );
        copy_tree(source, &path);
        TempCopy { path }
    }
}

impl Drop for TempCopy {
    fn drop(&mut self) {
        if let Some(parent) = self.path.parent() {
            let _ = std::fs::remove_dir_all(parent);
        }
    }
}

fn copy_tree(source: &Path, destination: &Path) {
    std::fs::create_dir_all(destination).expect("temp directory is writable");
    for entry in std::fs::read_dir(source).expect("fixture is readable") {
        let entry = entry.expect("fixture entry is readable");
        let target = destination.join(entry.file_name());
        if entry.file_type().expect("file type").is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), &target).expect("fixture file copies");
        }
    }
}
