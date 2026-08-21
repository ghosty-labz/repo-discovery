use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The specific, checkable basis for a claim: the file, where in it, and the rule that fired.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Evidence {
    /// Repository-relative, forward-slashed, so evidence is quotable without the local path.
    pub file: String,
    pub location: Location,
    /// Stable identifier of the rule that fired, e.g. `dotnet.sdk-web`. Names a rule, not a
    /// sentence, so a consumer can filter on it and a maintainer can find it.
    pub rule: String,
}

impl Evidence {
    pub fn whole_file(file: impl Into<String>, rule: impl Into<String>) -> Self {
        Evidence {
            file: file.into(),
            location: Location::File,
            rule: rule.into(),
        }
    }

    pub fn at_line(file: impl Into<String>, line: u32, rule: impl Into<String>) -> Self {
        Evidence {
            file: file.into(),
            location: Location::Line { line },
            rule: rule.into(),
        }
    }
}

/// Where in a file the evidence sits.
///
/// `File` is a real answer, not a missing one: marker-file rules are evidenced by the file's
/// existence, and a line number there would be invented.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "at", rename_all = "snake_case")]
pub enum Location {
    File,
    Line {
        line: u32,
    },
    Span {
        start_line: u32,
        start_column: u32,
        end_line: u32,
        end_column: u32,
    },
}
