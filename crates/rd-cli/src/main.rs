//! The repo-discovery command line.
//!
//! Two commands in M1: `analyze`, which writes an Analysis Document for a local working copy, and
//! `schema`, which writes the document's JSON Schema — the contract of ADR-0001, printable so a
//! consumer can validate against it without building the tool.

use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use rd_model::{Diagnostic, DiagnosticSubject, Severity, Tool};
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;

const TOOL_NAME: &str = "repo-discovery";

#[derive(Parser)]
#[command(
    name = "rd",
    version,
    about = "Inventory the architectural footprint of a codebase"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Write an Analysis Document for a local working copy to stdout.
    Analyze {
        /// The working copy to examine. Everything in the document is relative to it.
        path: PathBuf,
    },
    /// Write the JSON Schema of the Analysis Document to stdout.
    Schema,
}

fn main() -> ExitCode {
    match Cli::parse().command {
        Command::Analyze { path } => analyze(&path),
        Command::Schema => {
            print!("{}", rd_model::json_schema());
            ExitCode::SUCCESS
        }
    }
}

fn analyze(path: &std::path::Path) -> ExitCode {
    let tool = Tool {
        name: TOOL_NAME.to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
    };
    let generated_at = OffsetDateTime::now_utc()
        .format(&Rfc3339)
        .expect("UTC timestamps format");

    let document = match rd_discovery::analyze_local(path, tool, generated_at) {
        Ok(document) => document,
        // The only failures that reach here are tool failures — a path we cannot read. Everything
        // the repository itself got wrong is inside the document (ADR-0005 amendment).
        Err(err) => {
            eprintln!("rd: {err}");
            return ExitCode::FAILURE;
        }
    };

    for diagnostic in &document.diagnostics {
        eprintln!("rd: {}", render(diagnostic));
    }

    match serde_json::to_string_pretty(&document) {
        Ok(json) => {
            println!("{json}");
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("rd: could not serialize the document: {err}");
            ExitCode::FAILURE
        }
    }
}

/// Diagnostics go to stderr so that stdout stays a clean document — M3 pipes hundreds of these
/// through a shell.
fn render(diagnostic: &Diagnostic) -> String {
    let severity = match diagnostic.severity {
        Severity::Warning => "warning",
        Severity::Error => "error",
    };
    match &diagnostic.subject {
        DiagnosticSubject::Repository => format!("{severity}: {}", diagnostic.message),
        DiagnosticSubject::File { path } => {
            format!("{severity}: {path}: {}", diagnostic.message)
        }
    }
}
