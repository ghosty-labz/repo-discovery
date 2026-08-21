//! Assembling a Project once its manifest has had its say.

use rd_model::{Claim, Manifest, Project, RepositoryId, Scan};

use crate::walk::parent_of;

/// Everything a Project carries beyond what M1 can fill in is `not_scanned` — entry points,
/// resources, package dependencies and code size all arrive in later milestones, and until then
/// the document says so rather than showing an empty list (ADR-0005).
pub(crate) fn assemble(
    repository: &RepositoryId,
    relative_path: &str,
    name: String,
    manifest: Manifest,
    deployable: Scan<Claim<bool>>,
) -> Project {
    Project {
        id: format!("{}/{}", repository.value(), relative_path),
        key: relative_path.to_string(),
        name,
        manifest,
        manifest_path: relative_path.to_string(),
        root_path: parent_of(relative_path),
        deployable,
        entry_points: Scan::NotScanned,
        resources: Scan::NotScanned,
        package_dependencies: Scan::NotScanned,
        code_size: Scan::NotScanned,
    }
}
