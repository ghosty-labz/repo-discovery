use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::evidence::Evidence;

/// How far the tool will go in asserting something.
///
/// Deliberately ordinal rather than a number: a 0.0–1.0 field invites arithmetic, and averaging
/// confidences is the first step towards the composite score ADR-0006 refuses.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum Confidence {
    /// The manifest says so outright: `<OutputType>Exe</OutputType>`.
    Certain,
    /// A convention the framework enforces in practice.
    High,
    /// A convention that is usually followed.
    Medium,
    /// A guess worth recording and not worth acting on alone.
    Low,
}

/// A value the tool asserts, with the confidence and Evidence that entitle it to.
///
/// Used for claims that belong to something else — a Project's `deployable`, a Repository
/// Profile's archetypes — where a full [`Finding`] with its own identity would be overwrought.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(rename = "Claim_for_{T}")]
pub struct Claim<T> {
    pub value: T,
    pub confidence: Confidence,
    /// Never empty. A claim with no evidence is exactly what this model exists to prevent.
    pub evidence: Vec<Evidence>,
}

impl<T> Claim<T> {
    pub fn new(value: T, confidence: Confidence, evidence: Vec<Evidence>) -> Self {
        debug_assert!(!evidence.is_empty(), "a Claim is never asserted bare");
        Claim {
            value,
            confidence,
            evidence,
        }
    }
}

/// A single claim about the codebase, owned by exactly one Project (ADR-0007).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Finding {
    /// `{repository}/{project}/{finding-kind}/{key}` — stable across runs, so two documents about
    /// the same repository can be diffed.
    pub id: String,
    /// The identity of this finding within its kind and Project: a route template, a package name.
    pub key: String,
    pub confidence: Confidence,
    /// Never empty (glossary, *Finding*).
    pub evidence: Vec<Evidence>,
    pub detail: FindingDetail,
}

/// The kind of a Finding, and everything that kind carries.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum FindingDetail {
    /// An externally-triggerable unit of work.
    EntryPoint {
        entry_point: EntryPointKind,
        /// Human-facing name of the unit: `GET /orders/{id}`, `OrderPlacedHandler`.
        name: String,
        /// The framework whose conventions the Detector matched, e.g. `aspnet.mvc`, `express`.
        framework: String,
    },
    /// An external system the code talks to.
    Resource {
        resource: ResourceKind,
        /// What the code names it — a connection string name, a base address, a queue name.
        target: String,
    },
    /// A third-party library the code compiles or installs against.
    PackageDependency {
        name: String,
        /// As written in the manifest, not resolved: `^4.18.2`, `[6.0.0, 7.0.0)`.
        version_constraint: String,
        scope: DependencyScope,
    },
}

impl FindingDetail {
    pub fn kind(&self) -> FindingKind {
        match self {
            FindingDetail::EntryPoint { .. } => FindingKind::EntryPoint,
            FindingDetail::Resource { .. } => FindingKind::Resource,
            FindingDetail::PackageDependency { .. } => FindingKind::PackageDependency,
        }
    }
}

/// The kind of a Finding on its own, for identity and for addressing categories.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum FindingKind {
    EntryPoint,
    Resource,
    PackageDependency,
}

impl FindingKind {
    /// The segment this kind contributes to a Finding id.
    pub fn segment(self) -> &'static str {
        match self {
            FindingKind::EntryPoint => "entry_point",
            FindingKind::Resource => "resource",
            FindingKind::PackageDependency => "package_dependency",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum EntryPointKind {
    HttpRoute,
    MessageHandler,
    ScheduledJob,
    GrpcMethod,
    CliCommand,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ResourceKind {
    Database,
    MessageBroker,
    Cache,
    BlobStore,
    HttpApi,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum DependencyScope {
    Runtime,
    Development,
}
