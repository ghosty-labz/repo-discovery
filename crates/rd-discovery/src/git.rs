//! Deriving a Repository ID from a working copy's git remote.
//!
//! Identity is never fabricated (ADR-0005 amendment). A remote whose shape we do not recognise
//! yields a local-only ID with the reason attached, not a canonical-looking guess — because a
//! wrong ID silently corrupts every aggregate it enters and nothing downstream can detect it.

use std::path::Path;
use std::process::Command;

use rd_model::{Diagnostic, NO_PROJECT_SEGMENT, RepositoryId};

pub(crate) fn repository_id(root: &Path) -> (RepositoryId, Option<Diagnostic>) {
    let path = root.display().to_string();

    let Some(url) = remote_url(root) else {
        return (
            RepositoryId::local_only(&path, "no git remote"),
            Some(Diagnostic::repository_warning(
                "no git remote found; this document carries a local-only Repository ID and will \
                 not join with documents from the source system",
            )),
        );
    };

    match parse_remote_url(&url) {
        Some(id) => (id, None),
        None => (
            RepositoryId::local_only(&path, format!("unrecognised remote URL: {url}")),
            Some(Diagnostic::repository_warning(format!(
                "remote URL {url} does not match a known host shape; this document carries a \
                 local-only Repository ID"
            ))),
        ),
    }
}

/// `origin` if it exists, else the first remote git lists. Returns `None` when git is absent,
/// this is not a repository, or there are no remotes.
fn remote_url(root: &Path) -> Option<String> {
    if let Some(url) = git(root, &["remote", "get-url", "origin"]) {
        return Some(url);
    }
    let first = git(root, &["remote"])?.lines().next()?.trim().to_string();
    if first.is_empty() {
        return None;
    }
    git(root, &["remote", "get-url", &first])
}

fn git(root: &Path, args: &[&str]) -> Option<String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8(output.stdout).ok()?.trim().to_string();
    (!text.is_empty()).then_some(text)
}

/// Turn a remote URL into a canonical `{host}/{org}/{project}/{repo}` identity.
///
/// Two normalisations are deliberate, because the point of the ID is that a document produced
/// locally joins with one produced by `survey` against the Azure DevOps API:
///
/// * `ssh.dev.azure.com` and `{org}.visualstudio.com` both become `dev.azure.com`.
/// * Hosts with no project level between org and repository use [`NO_PROJECT_SEGMENT`].
pub fn parse_remote_url(url: &str) -> Option<RepositoryId> {
    let (host, path) = split_host_and_path(url.trim())?;
    let host = host.to_ascii_lowercase();
    let segments: Vec<&str> = path
        .trim_matches('/')
        .split('/')
        .filter(|segment| !segment.is_empty())
        .collect();

    // Azure DevOps, SSH: ssh.dev.azure.com:v3/{org}/{project}/{repo}
    if host == "ssh.dev.azure.com" {
        return match segments.as_slice() {
            ["v3", org, project, repo] => Some(RepositoryId::canonical(
                "dev.azure.com",
                *org,
                *project,
                *repo,
            )),
            _ => None,
        };
    }

    // Azure DevOps, HTTPS: dev.azure.com/{org}/{project}/_git/{repo}
    if host == "dev.azure.com" {
        return match segments.as_slice() {
            [org, project, "_git", repo] => Some(RepositoryId::canonical(
                "dev.azure.com",
                *org,
                *project,
                *repo,
            )),
            _ => None,
        };
    }

    // The pre-2018 host, which is the same org under a different name: {org}.visualstudio.com
    if let Some(org) = host.strip_suffix(".visualstudio.com") {
        return match segments.as_slice() {
            [project, "_git", repo] => Some(RepositoryId::canonical(
                "dev.azure.com",
                org,
                *project,
                *repo,
            )),
            ["DefaultCollection", project, "_git", repo] => Some(RepositoryId::canonical(
                "dev.azure.com",
                org,
                *project,
                *repo,
            )),
            _ => None,
        };
    }

    // github.com, and every other host with a flat {org}/{repo} namespace.
    match segments.as_slice() {
        [org, repo] => Some(RepositoryId::canonical(
            host,
            *org,
            NO_PROJECT_SEGMENT,
            *repo,
        )),
        _ => None,
    }
}

/// Split `scheme://[user@]host/path`, `[user@]host:path` (scp-style) or `file:///path` into host
/// and path, stripping any `.git` suffix from the path.
fn split_host_and_path(url: &str) -> Option<(&str, &str)> {
    let without_scheme = match url.split_once("://") {
        Some(("file", _)) => return None,
        Some((_, rest)) => rest,
        None => url,
    };
    let without_user = without_scheme
        .split_once('@')
        .map(|(_, rest)| rest)
        .unwrap_or(without_scheme);

    let (host, path) = match without_user.split_once('/') {
        Some((host, path)) if !host.contains(':') => (host, path),
        // scp-style, or an explicit port we do not carry into the ID.
        _ => {
            let (host, path) = without_user.split_once(':')?;
            (host, path)
        }
    };

    let path = path.strip_suffix(".git").unwrap_or(path);
    (!host.is_empty() && !path.is_empty()).then_some((host, path))
}

#[cfg(test)]
mod tests {
    use super::parse_remote_url;

    fn value(url: &str) -> Option<String> {
        parse_remote_url(url).map(|id| id.value().to_string())
    }

    #[test]
    fn azure_devops_https() {
        assert_eq!(
            value("https://dev.azure.com/contoso/Payments/_git/billing-api").as_deref(),
            Some("dev.azure.com/contoso/Payments/billing-api")
        );
    }

    #[test]
    fn azure_devops_https_with_user() {
        assert_eq!(
            value("https://contoso@dev.azure.com/contoso/Payments/_git/billing-api").as_deref(),
            Some("dev.azure.com/contoso/Payments/billing-api")
        );
    }

    #[test]
    fn azure_devops_ssh_normalises_to_the_https_host() {
        assert_eq!(
            value("git@ssh.dev.azure.com:v3/contoso/Payments/billing-api").as_deref(),
            Some("dev.azure.com/contoso/Payments/billing-api")
        );
    }

    #[test]
    fn legacy_visualstudio_host_is_the_same_org() {
        assert_eq!(
            value("https://contoso.visualstudio.com/Payments/_git/billing-api").as_deref(),
            Some("dev.azure.com/contoso/Payments/billing-api")
        );
        assert_eq!(
            value("https://contoso.visualstudio.com/DefaultCollection/Payments/_git/billing-api")
                .as_deref(),
            Some("dev.azure.com/contoso/Payments/billing-api")
        );
    }

    #[test]
    fn github_has_no_project_level() {
        assert_eq!(
            value("https://github.com/acme/widgets.git").as_deref(),
            Some("github.com/acme/-/widgets")
        );
        assert_eq!(
            value("git@github.com:acme/widgets.git").as_deref(),
            Some("github.com/acme/-/widgets")
        );
    }

    #[test]
    fn unrecognised_shapes_get_no_identity_rather_than_a_guess() {
        assert_eq!(value("file:///srv/git/widgets.git"), None);
        assert_eq!(value("https://gitlab.com/group/subgroup/widgets.git"), None);
        assert_eq!(value("not a url"), None);
    }
}
