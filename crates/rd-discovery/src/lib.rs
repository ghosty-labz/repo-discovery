//! Project discovery from a local working copy.
//!
//! This is M1's half of the tool: find every unit declared by a build manifest, decide whether
//! each is deployable, and derive the Repository ID everything is keyed by. No parsing, no
//! network — the survey depth of ADR-0005, taken from a path on disk.

mod dotnet;
mod git;
mod node;
mod project;
mod text;
mod walk;

use std::io;
use std::path::{Path, PathBuf};

use rd_model::{AnalysisDocument, Depth, Diagnostic, Project, RepositoryId, Scan, Source, Tool};

pub use git::parse_remote_url;

/// What one pass over a working copy found.
pub struct Discovery {
    pub repository: RepositoryId,
    /// Sorted by [`Project::key`], so two runs over the same tree produce identical documents.
    pub projects: Vec<Project>,
    pub diagnostics: Vec<Diagnostic>,
}

/// The run could not start. Reserved for tool failure — a bad path — because source-level
/// problems become [`Diagnostic`]s instead (ADR-0005 amendment).
#[derive(Debug)]
pub enum DiscoveryError {
    NotADirectory(PathBuf),
    Unreadable(PathBuf, io::Error),
}

impl std::fmt::Display for DiscoveryError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DiscoveryError::NotADirectory(path) => {
                write!(f, "not a directory: {}", path.display())
            }
            DiscoveryError::Unreadable(path, err) => {
                write!(f, "cannot read {}: {err}", path.display())
            }
        }
    }
}

impl std::error::Error for DiscoveryError {}

/// Discover the Projects under `root`.
///
/// Everything in the resulting document is relative to `root`, including when `root` is a
/// subdirectory of a repository: the Repository ID still comes from that repository's remote, but
/// only what lies under `root` is examined.
pub fn discover(root: &Path) -> Result<Discovery, DiscoveryError> {
    let root = root
        .canonicalize()
        .map_err(|err| DiscoveryError::Unreadable(root.to_path_buf(), err))?;
    if !root.is_dir() {
        return Err(DiscoveryError::NotADirectory(root));
    }

    let mut diagnostics = Vec::new();
    let (repository, identity_diagnostic) = git::repository_id(&root);
    diagnostics.extend(identity_diagnostic);

    let manifests = walk::find_manifests(&root, &mut diagnostics);
    let mut projects: Vec<Project> = manifests
        .into_iter()
        .map(|manifest| match manifest.manifest {
            rd_model::Manifest::Csproj => dotnet::project(
                &repository,
                &root,
                &manifest.relative_path,
                &mut diagnostics,
            ),
            rd_model::Manifest::PackageJson => node::project(
                &repository,
                &root,
                &manifest.relative_path,
                &mut diagnostics,
            ),
        })
        .collect();
    projects.sort_by(|a, b| a.key.cmp(&b.key));

    Ok(Discovery {
        repository,
        projects,
        diagnostics,
    })
}

/// The M1 `analyze` operation: a survey-depth Analysis Document taken from a local working copy.
///
/// Survey rather than full because nothing here is parsed — Projects come from their manifests
/// and every other category says `not_scanned`. That is a complete document under ADR-0005, not a
/// stub, and a later full run of the same repository cleanly supersedes it.
pub fn analyze_local(
    root: &Path,
    tool: Tool,
    generated_at: impl Into<String>,
) -> Result<AnalysisDocument, DiscoveryError> {
    let discovery = discover(root)?;

    let mut document = AnalysisDocument::new(
        Depth::Survey,
        Source::LocalWorkingCopy,
        discovery.repository,
        generated_at,
        tool,
    );
    document.projects = Scan::scanned(discovery.projects);
    document.diagnostics = discovery.diagnostics;
    Ok(document)
}
