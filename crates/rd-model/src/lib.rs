//! The Analysis Document — the single deliverable of one repository analysis.
//!
//! The types here are the tool's hardest compatibility contract (ADR-0001): every human report is
//! a rendering of this document and may not contain more than it does. Two rules shape the whole
//! module and are worth stating before the code:
//!
//! * **Absence is never information** (ADR-0005). Every finding category is a [`Scan`], so
//!   "we looked and found none" and "we never looked" are different JSON. No category is an
//!   `Option`, and no list is empty-by-default.
//! * **Nothing is asserted bare** (glossary, *Finding*). A claim about the codebase carries a
//!   [`Confidence`] and the [`Evidence`] that produced it — see [`Claim`] and [`Finding`].

mod document;
mod evidence;
mod finding;
mod project;
mod repository;
mod scan;

pub use document::{
    AnalysisDocument, Archetype, Depth, Diagnostic, DiagnosticSubject, RepositoryProfile,
    RuntimeGeneration, Severity, Source, StackName, StackPresence, Tool,
};
pub use evidence::{Evidence, Location};
pub use finding::{
    Claim, Confidence, DependencyScope, EntryPointKind, Finding, FindingDetail, FindingKind,
    ResourceKind,
};
pub use project::{CodeSize, LineCount, Manifest, Project};
pub use repository::{NO_PROJECT_SEGMENT, RepositoryId};
pub use scan::Scan;

/// The version of the Analysis Document schema these types describe.
///
/// Breaking-changeable while `0.x` (see *Schema freeze* in `docs/PLAN.md`); it freezes at `1.0`
/// once real Detectors have proved the shape.
pub const SCHEMA_VERSION: &str = "0.1.0";

/// The published JSON Schema for [`AnalysisDocument`], generated from these types.
///
/// `docs/schema/analysis-document-0.1.0.json` is this string, checked in so consumers can fetch
/// the contract without building the tool; `schema_file_is_current` guards the two against drift.
pub fn json_schema() -> String {
    let schema = schemars::schema_for!(AnalysisDocument);
    let mut json = serde_json::to_string_pretty(&schema).expect("schema serializes");
    json.push('\n');
    json
}
