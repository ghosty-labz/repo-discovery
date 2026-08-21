//! Finding build manifests, and staying out of directories that only contain build output.

use std::path::Path;

use rd_model::{Diagnostic, Manifest};
use walkdir::WalkDir;

/// Directories never descended into, beyond the blanket rule on dot-directories below.
///
/// Two reasons, both from ADR-0008's argument about generated code: build output holds copies of
/// manifests that would double-count Projects, and `node_modules` holds tens of thousands of
/// `package.json` files that are somebody else's Projects, not this repository's.
const SKIP_DIRECTORIES: &[&str] = &[
    "TestResults",
    "bin",
    "coverage",
    "dist",
    "node_modules",
    "obj",
    "out",
    "target",
];

pub struct FoundManifest {
    pub manifest: Manifest,
    /// Repository-relative, forward-slashed.
    pub relative_path: String,
}

pub fn find_manifests(root: &Path, diagnostics: &mut Vec<Diagnostic>) -> Vec<FoundManifest> {
    let mut found = Vec::new();

    let walker = WalkDir::new(root)
        .follow_links(false)
        .into_iter()
        .filter_entry(|entry| {
            entry.depth() == 0 || !entry.file_type().is_dir() || !is_skipped(entry.file_name())
        });

    for entry in walker {
        let entry = match entry {
            Ok(entry) => entry,
            Err(err) => {
                // A directory we cannot read is a hole in the document, not a reason to abandon
                // the run (ADR-0005 amendment).
                let path = err
                    .path()
                    .map(|path| relative(root, path))
                    .unwrap_or_else(|| "<unknown>".to_string());
                diagnostics.push(Diagnostic::file_warning(
                    path,
                    format!("skipped while walking: {err}"),
                ));
                continue;
            }
        };
        if !entry.file_type().is_file() {
            continue;
        }
        let name = entry.file_name().to_string_lossy();
        let manifest = if name.eq_ignore_ascii_case("package.json") {
            Manifest::PackageJson
        } else if name.to_ascii_lowercase().ends_with(".csproj") {
            Manifest::Csproj
        } else {
            continue;
        };
        found.push(FoundManifest {
            manifest,
            relative_path: relative(root, entry.path()),
        });
    }

    found
}

fn is_skipped(name: &std::ffi::OsStr) -> bool {
    let name = name.to_string_lossy();
    // Every dot-directory, not a list of them. `.git`, `.next`, `.turbo`, `.yarn`, `.venv`,
    // `.output` and `.sst` are all tool territory, and the list of tools grows faster than we
    // would update it — a real Project is not declared inside a hidden directory.
    if name.starts_with('.') {
        return true;
    }
    SKIP_DIRECTORIES
        .iter()
        .any(|skip| skip.eq_ignore_ascii_case(name.as_ref()))
}

/// Repository-relative and forward-slashed, so a document produced on Windows reads the same as
/// one produced on macOS.
pub fn relative(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .components()
        .map(|component| component.as_os_str().to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join("/")
}

/// The directory part of a repository-relative path; `""` for a manifest at the root.
pub fn parent_of(relative_path: &str) -> String {
    match relative_path.rfind('/') {
        Some(index) => relative_path[..index].to_string(),
        None => String::new(),
    }
}
