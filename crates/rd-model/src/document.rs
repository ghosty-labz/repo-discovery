use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::SCHEMA_VERSION;
use crate::finding::Claim;
use crate::project::Project;
use crate::repository::RepositoryId;
use crate::scan::Scan;

/// Everything one run found about one repository.
///
/// One document type covers both depths (ADR-0005). A `survey` is not a stub of a `full`
/// analysis: it is complete and self-describing, and a `full` run of the same repository cleanly
/// supersedes it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct AnalysisDocument {
    /// The Analysis Document schema version this document was written against.
    pub schema_version: String,
    pub depth: Depth,
    pub source: Source,
    pub repository: RepositoryId,
    /// RFC 3339, UTC.
    pub generated_at: String,
    pub tool: Tool,
    /// What the repository appears to be. Populated by `survey` from marker files (M2).
    pub profile: Scan<RepositoryProfile>,
    pub projects: Scan<Vec<Project>>,
    /// Everything that went wrong without failing the run. Empty means nothing did.
    pub diagnostics: Vec<Diagnostic>,
}

impl AnalysisDocument {
    /// A document with nothing scanned yet — the honest starting point, since every category
    /// says `not_scanned` until something looks.
    pub fn new(
        depth: Depth,
        source: Source,
        repository: RepositoryId,
        generated_at: impl Into<String>,
        tool: Tool,
    ) -> Self {
        AnalysisDocument {
            schema_version: SCHEMA_VERSION.to_string(),
            depth,
            source,
            repository,
            generated_at: generated_at.into(),
            tool,
            profile: Scan::NotScanned,
            projects: Scan::NotScanned,
            diagnostics: Vec::new(),
        }
    }
}

/// How thoroughly the repository was examined.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Depth {
    /// Marker files and manifests only; nothing parsed.
    Survey,
    /// A working copy, parsed by Frontends and read by Detectors.
    Full,
}

/// Where the bytes came from. A survey run against a local path is still a survey, but a reader
/// deserves to know it never touched the source system.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Source {
    LocalWorkingCopy,
    AzureDevOpsApi,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Tool {
    pub name: String,
    pub version: String,
}

/// The conclusion of a survey: what this repository appears to be, reached without cloning.
///
/// Both lists are sets with confidences rather than single labels — a real repository is several
/// archetypes at once, and a monorepo is several stacks at once.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct RepositoryProfile {
    pub stacks: Vec<Claim<StackPresence>>,
    pub archetypes: Vec<Claim<Archetype>>,
}

/// A stack found in the repository, and which runtime generation it targets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct StackPresence {
    pub stack: StackName,
    pub generation: RuntimeGeneration,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum StackName {
    DotNet,
    Node,
}

/// The headline signal of a survey: which side of the .NET divide a repository sits on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum RuntimeGeneration {
    /// `<TargetFrameworkVersion>`, `packages.config`, `Global.asax`.
    DotNetFramework,
    /// SDK-style: `<Project Sdk="Microsoft.NET.Sdk">`.
    DotNetModern,
    /// Not applicable to this stack, or not determinable from what was read.
    Unknown,
}

/// What a repository is *for*.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Archetype {
    WebApi,
    Worker,
    FrontendApp,
    Library,
    Monolith,
    Infrastructure,
}

/// Something that went wrong, recorded in the document rather than thrown.
///
/// Source-level problems never fail a run (ADR-0005 amendment): the process still exits zero and
/// the caller learns what happened from here and from the category statuses.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Diagnostic {
    pub severity: Severity,
    pub subject: DiagnosticSubject,
    pub message: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    /// Something was skipped or degraded; the document is still usable for it.
    Warning,
    /// Something the document was supposed to contain is missing or wrong.
    Error,
}

/// What a diagnostic is about, so a caller can attribute it without parsing the message.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "about", rename_all = "snake_case")]
pub enum DiagnosticSubject {
    Repository,
    /// Repository-relative, forward-slashed.
    File {
        path: String,
    },
}

impl Diagnostic {
    pub fn file_warning(path: impl Into<String>, message: impl Into<String>) -> Self {
        Diagnostic {
            severity: Severity::Warning,
            subject: DiagnosticSubject::File { path: path.into() },
            message: message.into(),
        }
    }

    pub fn repository_warning(message: impl Into<String>) -> Self {
        Diagnostic {
            severity: Severity::Warning,
            subject: DiagnosticSubject::Repository,
            message: message.into(),
        }
    }
}
