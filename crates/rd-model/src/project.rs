use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::finding::{Claim, Finding};
use crate::scan::Scan;

/// A unit declared by a build manifest, and the level everything is attributed to (ADR-0007).
///
/// Repository-level numbers are sums over Projects. Nothing hangs off the repository directly,
/// because "213 Entry Points" across a forty-project solution cannot say which deployable owns
/// them, and migration is planned per deployable.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Project {
    /// `{repository}/{project}` — the prefix every Finding id in this Project extends.
    pub id: String,
    /// The Project's identity within its repository: the repository-relative manifest path.
    pub key: String,
    /// What to call it in a report: the `.csproj` file stem, or `package.json`'s `name`.
    pub name: String,
    pub manifest: Manifest,
    /// Repository-relative, forward-slashed path of the manifest.
    pub manifest_path: String,
    /// Repository-relative, forward-slashed directory the manifest sits in. `""` at the root.
    pub root_path: String,
    /// Whether this Project is a thing that gets deployed, as opposed to a library that gets
    /// referenced. The deployable is the unit that gets migrated (ADR-0007), so this drives
    /// planning more than any other single field — hence a Claim rather than a bare bool, and a
    /// Scan around it so that an unreadable manifest reads as `failed` rather than as "library".
    pub deployable: Scan<Claim<bool>>,
    pub entry_points: Scan<Vec<Finding>>,
    pub resources: Scan<Vec<Finding>>,
    pub package_dependencies: Scan<Vec<Finding>>,
    pub code_size: Scan<CodeSize>,
}

/// The kind of build manifest that declared a Project.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Manifest {
    /// A `.csproj`, SDK-style or legacy.
    Csproj,
    /// A `package.json`, application or workspace member or workspace root.
    PackageJson,
}

/// Code size, never reduced to one number (ADR-0008).
///
/// `total` is `source` + `generated` + `migrations`; all four are reported so a consumer can see
/// the split that a single "lines of code" figure would hide. Measured by the host, because it
/// must cover the SQL, XML and config files no Frontend parses.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct CodeSize {
    pub total: LineCount,
    pub source: LineCount,
    pub generated: LineCount,
    /// EF migrations: genuinely generated, so counting them as source overstates the work — but
    /// the best surviving evidence of a schema, so discarding them destroys signal.
    pub migrations: LineCount,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct LineCount {
    pub code: u64,
    pub comment: u64,
    pub blank: u64,
}
