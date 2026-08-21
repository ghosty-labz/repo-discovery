//! The two properties the document shape exists to guarantee, tested at the JSON level because
//! that — not the Rust type — is what a consumer sees.

use rd_model::{
    AnalysisDocument, Claim, Confidence, Depth, Evidence, RepositoryId, Scan, Source, Tool,
};
use serde_json::json;

fn document() -> AnalysisDocument {
    AnalysisDocument::new(
        Depth::Survey,
        Source::LocalWorkingCopy,
        RepositoryId::canonical("dev.azure.com", "contoso", "Payments", "billing-api"),
        "2026-08-20T00:00:00Z",
        Tool {
            name: "repo-discovery".to_string(),
            version: "0.1.0".to_string(),
        },
    )
}

#[test]
fn found_nothing_and_never_looked_are_different_json() {
    let mut looked = document();
    looked.projects = Scan::scanned(Vec::new());

    let never_looked = serde_json::to_value(&document().projects).unwrap();
    let found_nothing = serde_json::to_value(&looked.projects).unwrap();

    assert_eq!(never_looked, json!({ "status": "not_scanned" }));
    assert_eq!(found_nothing, json!({ "status": "scanned", "value": [] }));
    assert_ne!(never_looked, found_nothing);
}

#[test]
fn a_failed_category_says_why() {
    let failed: Scan<Vec<u8>> = Scan::failed("plugin died during handshake");
    assert_eq!(
        serde_json::to_value(&failed).unwrap(),
        json!({ "status": "failed", "reason": "plugin died during handshake" })
    );
}

#[test]
fn a_local_only_id_is_not_shaped_like_a_canonical_one() {
    let local = RepositoryId::local_only("/home/dev/work/billing-api", "no git remote");
    assert_eq!(local.value(), "local-only:billing-api");
    assert_eq!(
        local.value().matches('/').count(),
        0,
        "a local-only id must not look like {{host}}/{{org}}/{{project}}/{{repo}}"
    );

    let canonical = RepositoryId::canonical("dev.azure.com", "contoso", "Payments", "billing-api");
    assert_eq!(
        canonical.value(),
        "dev.azure.com/contoso/Payments/billing-api"
    );
}

#[test]
fn a_document_round_trips() {
    let mut original = document();
    original.projects = Scan::scanned(vec![rd_model::Project {
        id: "dev.azure.com/contoso/Payments/billing-api/src/Api/Api.csproj".to_string(),
        key: "src/Api/Api.csproj".to_string(),
        name: "Api".to_string(),
        manifest: rd_model::Manifest::Csproj,
        manifest_path: "src/Api/Api.csproj".to_string(),
        root_path: "src/Api".to_string(),
        deployable: Scan::scanned(Claim::new(
            true,
            Confidence::Certain,
            vec![Evidence::at_line("src/Api/Api.csproj", 1, "dotnet.sdk-web")],
        )),
        entry_points: Scan::NotScanned,
        resources: Scan::NotScanned,
        package_dependencies: Scan::NotScanned,
        code_size: Scan::NotScanned,
    }]);

    let json = serde_json::to_string(&original).unwrap();
    let parsed: AnalysisDocument = serde_json::from_str(&json).unwrap();
    assert_eq!(parsed, original);
}
