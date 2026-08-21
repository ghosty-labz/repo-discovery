use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The status of one finding category, and its contents when there are any.
///
/// This is ADR-0005 in a type: a category is never simply missing from a document. A `survey`
/// document is complete rather than truncated because everything it did not look for says so.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "status", rename_all = "snake_case")]
// Named per instantiation, so a consumer reading the schema sees `Scan_for_Project` rather than
// `Scan2` and knows which category it is looking at.
#[schemars(rename = "Scan_for_{T}")]
pub enum Scan<T> {
    /// We looked. `value` is what was there — possibly nothing.
    Scanned { value: T },
    /// We did not look, so this document says nothing either way.
    NotScanned,
    /// We tried and could not. Recorded here rather than failing the run (ADR-0005 amendment).
    Failed { reason: String },
}

impl<T> Scan<T> {
    pub fn scanned(value: T) -> Self {
        Scan::Scanned { value }
    }

    pub fn failed(reason: impl Into<String>) -> Self {
        Scan::Failed {
            reason: reason.into(),
        }
    }

    /// The contents, if this category was scanned. `None` here means *not scanned or failed* —
    /// which is why callers outside the model should generally match on the variant instead.
    pub fn value(&self) -> Option<&T> {
        match self {
            Scan::Scanned { value } => Some(value),
            Scan::NotScanned | Scan::Failed { .. } => None,
        }
    }

    pub fn is_scanned(&self) -> bool {
        matches!(self, Scan::Scanned { .. })
    }
}
