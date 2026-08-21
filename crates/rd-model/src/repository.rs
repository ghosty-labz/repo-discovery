use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The segment used where a host has no project level between org and repository.
///
/// GitHub has no equivalent of an Azure DevOps project, and inventing one — repeating the org, or
/// repeating the repository name — would produce an ID that looks canonical and joins wrongly.
pub const NO_PROJECT_SEGMENT: &str = "-";

/// The identity a repository keeps across every document about it.
///
/// Identity is never fabricated (ADR-0005 amendment): a repository with no usable remote gets a
/// local-only ID that is *shaped differently* from a canonical one, so nothing downstream can
/// mistake it for the real thing or silently aggregate over it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum RepositoryId {
    /// `{host}/{org}/{project}/{repo}`, from the source system or the git remote.
    Canonical {
        /// The four segments joined, for use as a key.
        value: String,
        host: String,
        org: String,
        /// [`NO_PROJECT_SEGMENT`] where the host has no project level.
        project: String,
        repo: String,
    },
    /// No usable remote. Deliberately not four segments.
    LocalOnly {
        /// `local-only:{directory-name}`.
        value: String,
        /// The absolute path this document was produced from, which is all the identity there is.
        path: String,
        /// Why no canonical ID was available, so a reader knows whether it is fixable.
        reason: String,
    },
}

impl RepositoryId {
    pub fn canonical(
        host: impl Into<String>,
        org: impl Into<String>,
        project: impl Into<String>,
        repo: impl Into<String>,
    ) -> Self {
        let (host, org, project, repo) = (host.into(), org.into(), project.into(), repo.into());
        RepositoryId::Canonical {
            value: format!("{host}/{org}/{project}/{repo}"),
            host,
            org,
            project,
            repo,
        }
    }

    pub fn local_only(path: impl Into<String>, reason: impl Into<String>) -> Self {
        let path = path.into();
        let name = path
            .rsplit(['/', '\\'])
            .find(|segment| !segment.is_empty())
            .unwrap_or("unnamed");
        RepositoryId::LocalOnly {
            value: format!("local-only:{name}"),
            reason: reason.into(),
            path,
        }
    }

    /// The key form, and the first segment of every Project and Finding id beneath it.
    pub fn value(&self) -> &str {
        match self {
            RepositoryId::Canonical { value, .. } | RepositoryId::LocalOnly { value, .. } => value,
        }
    }
}
