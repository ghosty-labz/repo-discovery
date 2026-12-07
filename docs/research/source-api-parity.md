# GitHub vs Azure DevOps API parity for surveys

Research for [#3](https://github.com/ghosty-labz/repo-discovery/issues/3) (map: #1). Feeds #6 (Source
System seam, Repository ID) and #9 (how full audits obtain clones). **This document records facts;
it makes no decision.**

Sources are primary only: `docs.github.com`, `cli.github.com` (GitHub's own CLI manual) and
`learn.microsoft.com`. Read on 2026-12-06. GitHub REST pages are `apiVersion=2022-11-28`; ADO REST
pages are `azure-devops-rest-7.1` unless noted. Anything marked **UNVERIFIED** was not stated by the
cited page.

## Summary

- Both systems can list repositories, return a whole recursive tree in one call, and fetch a blob by
  SHA, all with read-only credentials. A survey needs no clone on either side.
- **Recursive trees.** GitHub caps a recursive tree at **100,000 entries / 7 MB** and sets
  `truncated: true` past that; the documented fallback is a non-recursive walk. ADO's
  `recursionLevel=Full` (Items) and `recursive=true` (Trees) document **no cap and no truncation
  flag**. Absence of a documented limit is not proof that no limit exists.
- **Rate limiting works differently.** GitHub gives a fixed budget: 5,000 REST requests per hour per
  user or installation (15,000 on Enterprise Cloud), plus secondary limits (100 concurrent, 900
  points per minute). ADO measures abstract load (TSTUs, 200 per sliding 5 minutes). It **delays**
  requests before it blocks them (HTTP 429), and you can't compute an operation's cost in advance.
- **Branch protection permissions are uneven.** GitHub classic branch protection, Dependabot
  security updates, vulnerability alerts and code-scanning default setup need **Administration:
  read**. Rulesets and the effective rules for a branch need only **Metadata: read**. On ADO, every
  policy endpoint is documented with the `vso.code` scope, the same scope that reads code.
- **No CODEOWNERS on ADO.** GitHub has a CODEOWNERS file plus an enforcement switch. ADO's
  equivalent is a *Required reviewers* policy with `filenamePatterns`, stored in policy settings
  rather than in a file.
- **ADO is moving off PATs.** Microsoft recommends Entra tokens over PATs, and global PATs are being
  retired (the page gives two dates; see Auth). Service principals and managed identities need
  **Basic** access to read Repos, and each one uses a license.

## Parity table

| Capability | GitHub | Azure DevOps |
|---|---|---|
| **List repositories** | `GET /orgs/{org}/repos`. `per_page` max 100 (default 30), page-number pagination. `type` = all/public/private/forks/sources/member. Fine-grained: **Metadata: read**. [1][2] | `GET https://dev.azure.com/{organization}/{project}/_apis/git/repositories?api-version=7.1`. `{project}` is optional in the path. Options `includeHidden`, `includeAllUrls`, `includeLinks`. **No pagination parameter documented.** Scope `vso.code`. [10] |
| List projects (ADO only) | n/a (GitHub has no project level above the repository) | `GET https://dev.azure.com/{organization}/_apis/projects?api-version=7.1`. `$top`, `$skip`, `continuationToken`. Scope `vso.project` or `vso.profile`. [11] |
| Repo metadata fields | `default_branch`, `archived`, `fork`, `size`, `language`; `security_and_analysis` (see below) [1] | `id` (uuid), `name`, `project`, `defaultBranch` (as `refs/heads/...`), `size` ("Compressed size (bytes)"), `isDisabled`, `isFork`, `isInMaintenance`, `remoteUrl`, `sshUrl`, `webUrl`. **No archived flag and no primary language.** [10] |
| Stable identifier | Node/numeric IDs exist; not researched here | `id` is a uuid. "Identifiers are globally unique, but several projects may contain a repository of the same name." [13][15] |
| **Full recursive tree, one call** | `GET /repos/{owner}/{repo}/git/trees/{tree_sha}?recursive=1`. "The limit for the tree array is 100,000 entries with a maximum size of 7 MB when using the recursive parameter." If `truncated` is true, "use the non-recursive method … and fetch one sub-tree at a time." **Contents: read.** [3][2] | (a) Items: `GET …/_apis/git/repositories/{repositoryId}/items?scopePath=/&recursionLevel=Full&api-version=7.1`, which returns `GitItem[]` (`path`, `objectId`, `gitObjectType`, `isFolder`, optional `contentMetadata`). (b) Trees: `GET …/_apis/git/repositories/{repositoryId}/trees/{sha1}?recursive=true&api-version=7.1`, which returns `treeEntries[]` with `relativePath`, `objectId`, `gitObjectType`, `mode`, `size`. **No entry or size limit and no truncation flag documented on either.** Scope `vso.code`. [12][13] |
| Tree via GraphQL | `Tree.entries` returns `TreeEntry` (`path`, `size`, `extension`, `language`, `lineCount`, `isGenerated`, `object`). **No recursive argument is documented**, so each level is nested by hand. [7] | n/a (ADO has no GraphQL API) |
| Directory listing | `GET /repos/{owner}/{repo}/contents/{path}`: "upper limit of 1,000 files for a directory". [4] | Items with `recursionLevel=OneLevel`. No limit documented. [12] |
| **Fetch a file by path** | `GET /repos/{owner}/{repo}/contents/{path}`. ≤1 MB: all features. 1–100 MB: only the `raw` or `object` media types. >100 MB: not supported. `application/vnd.github.raw+json` returns raw bytes. **Contents: read.** [4][2] | `GET …/items?path={path}&api-version=7.1`, with `includeContent=true` for JSON or `Accept: application/octet-stream` / `text/plain` for raw bytes. Also `resolveLfs`. **No size limit documented on the endpoint.** Repo files "should be no larger than 100 MB". Scope `vso.code`. [14][16] |
| **Fetch a blob by SHA** | `GET /repos/{owner}/{repo}/git/blobs/{file_sha}`. Up to 100 MB. JSON content is always base64. The raw media type is available. **Contents: read.** [5][2] | `GET …/_apis/git/repositories/{repositoryId}/blobs/{sha1}?api-version=7.1`. `$format` = json/zip/text/octetstream. Scope `vso.code`. [15] |
| **Batch blob fetch** | None in REST. In GraphQL, `Blob.text` / `isTruncated` / `byteSize` can be requested for many objects in one query (point-costed; see rate limits). [7][8] | `POST …/_apis/git/repositories/{repositoryId}/blobs?api-version=7.1` with a body of blob SHA1s returns **a zip of many blobs in one call**. **No maximum count documented.** Scope `vso.code`. [17] |
| Archive of whole repo (relevant to #9) | `GET /repos/{owner}/{repo}/tarball/{ref}` and `/zipball/{ref}` return a 302 redirect. "For private repositories, these links are temporary and expire after five minutes." [4] | Items or Trees with `$format=zip`. [12][13] |
| **Primary rate limit** | REST: 60/h unauthenticated. 5,000/h per user (PAT). App installation: 5,000/h minimum, +50 per repo over 20 and +50 per user over 20, max 12,500. Enterprise Cloud: 15,000/h. GraphQL: 5,000 points/h (10,000 for Enterprise Cloud apps or installations). [6][8] | No per-hour request budget. Delays start when "personal usage exceeds 200 times the consumption of a typical user within a sliding five-minute window". "The global limit is 200 TSTUs within any sliding five-minute window." Delays range "from a few milliseconds per request up to 30 seconds", then HTTP 429 (`TF400733`). "You can't calculate usage in TSTUs for an action with a formula." [18] |
| **Secondary limits** | 100 concurrent requests (REST and GraphQL combined). 900 points/min REST (GET = 1). 2,000 points/min GraphQL. 90 s CPU per 60 s. GraphQL: 10 s timeout, 500,000 nodes, `first`/`last` 1–100. Advice: "make requests serially instead of concurrently." [6][8][9] | None beyond the TSTU model is documented. [18] |
| **Throttling headers** | `x-ratelimit-limit`, `-remaining`, `-used`, `-reset` (epoch s), `-resource`, `retry-after` on secondary limits. A primary-limit breach returns 403/429 with remaining = 0. [6] | `Retry-After` (s), `X-RateLimit-Resource`, `X-RateLimit-Delay`, `X-RateLimit-Limit`, `X-RateLimit-Remaining`, `X-RateLimit-Reset` (epoch), `X-RateLimit-Cost` (TSTUs for this request). All except Delay "are sent before requests start getting delayed". With `Retry-After`, "The response still returns HTTP 200". [18] |
| Cheap re-reads | Conditional `If-None-Match` returning 304 "does not count against your primary rate limit". [9] | **UNVERIFIED** (not documented on the pages read). |
| Raising limits | GitHub App installations scale up to 12,500/h (15,000 on Enterprise Cloud). [6] | Assign the integration identity the **Basic + Test Plans** access level: "Only the Basic + Test Plans access level provides an increase to these limits." [18] |
| **Branch protection** | Classic: `GET /repos/{owner}/{repo}/branches/{branch}/protection` returns `required_pull_request_reviews.require_code_owner_reviews`, `required_approving_review_count` (0–6) and `required_status_checks`. Needs **Administration: read**. Per branch; the page has no list-all-protected-branches endpoint. Protected branches on private repos need Pro/Team/Enterprise. [19][2] | `GET …/{project}/_apis/git/policy/configurations?repositoryId=&refName=&policyType=&$top=&continuationToken=&api-version=7.1`. With repo+ref set it "returns all policy configurations that *apply* to a particular branch". With repo only, all that apply to the repo. Paged via the `x-ms-continuationtoken` header. Each item has `isEnabled`, `isBlocking`, `isDeleted`, `type`, and `settings` (JSON whose shape depends on the type). Scope `vso.code`. [20] Project-wide list: `GET …/{project}/_apis/policy/configurations` (its `scope` parameter is "legacy"). [21] |
| **Rulesets** | `GET /repos/{owner}/{repo}/rulesets` (`includes_parents` default true) and `GET /repos/{owner}/{repo}/rules/branches/{branch}` (effective rules for a branch). Both need **Metadata: read**. Org: `GET /orgs/{org}/rulesets` needs **org Administration: read**. "bypass_actors … only returned if the user … has write access to the ruleset." [22][2] | No separate ruleset concept. Policies are scoped by `repositoryId` (null = project-wide) plus `refName` with `matchKind` Exact/Prefix. [21] |
| **Required reviewers / code owners** | CODEOWNERS file in `.github/`, root or `docs/`, "in that order", using the first found, under 3 MB. Enforced by "Require review from Code Owners" (branch protection) or the ruleset `pull_request.require_code_owner_review`. Syntax errors: `GET /repos/{owner}/{repo}/codeowners/errors?ref=` needs **Contents: read**. [23][1][22][2] | Policy type *Required reviewers* (`fd2167ab-b0be-447a-8ec8-39368250530e`). Settings include `requiredReviewerIds` and `filenamePatterns`. *Minimum approval count* (`fa4e907d-c16b-4a4c-9dfa-4906e5d171dd`) has `minimumApproverCount` and `creatorVoteCounts`. [21] **No CODEOWNERS file feature appears in the ADO docs read** (a negative finding; not proven absent). |
| **Build validation / status checks** | `required_status_checks` inside branch protection, or a ruleset rule. [19] | Policy type *Build* (`0609b952-1397-4640-95ec-e00a01b2c241`) with `settings.buildDefinitionId`. Status-check and path-filter options are documented in the UI guide. [21][24] Type catalogue: `GET …/{project}/_apis/policy/types` (scope `vso.code`). [25] |
| **Security settings** | `security_and_analysis` on `GET /repos/{owner}/{repo}` and in the org repo list (`advanced_security`, `code_security`, `dependabot_security_updates`, `secret_scanning`, `secret_scanning_push_protection`, …). Visible only to repo admins, org owners or security managers. [1] `GET /repos/{o}/{r}/vulnerability-alerts` returns 204 if enabled, 404 if not. `GET /repos/{o}/{r}/automated-security-fixes`. `GET /repos/{o}/{r}/code-scanning/default-setup`. All three need **Administration: read**. `GET /repos/{o}/{r}/private-vulnerability-reporting` needs **Metadata: read**. [1][2] | `GET https://advsec.dev.azure.com/{organization}/{project}/_apis/management/repositories/{repository}/enablement?api-version=7.2-preview.3` (**preview**). Returns `codeSecurityEnabled`, `codeQLEnabled`, `dependencyScanningInjectionEnabled`, `secretProtectionEnabled`, `blockPushes` (only with `includeAllProperties=true`). Scope **`vso.advsec`**. [26] |
| Dependabot config | Marker file: "Check the `dependabot.yml` configuration file in to the `.github` directory". [27] | No Dependabot. Nearest equivalent is Advanced Security dependency scanning (above). |
| Permission to *configure* (not read) | Branch protection write needs admin. [19] | "Project Administrators … or … repository-level **Edit policies**." The minimum *read* permission for policies is **UNVERIFIED** beyond the `vso.code` scope. [24] |

## Auth options

### GitHub

- **Fine-grained PAT**: "limited to access resources owned by a single user or organization". If the
  org requires approval, the token "will only be able to read public resources until it is
  approved". One token cannot span several orgs. An org or enterprise policy may cap its lifetime. [28]
- **Classic PAT**: needs the `repo` scope for private repos, and "will grant access to all
  repositories within the organizations that you have access to". Org owners can restrict classic
  PATs (requests then fail with 403). [28]
- **GitHub App**: authenticates as itself with a JWT and exchanges it for an installation token via
  `POST /app/installations/{installation_id}/access_tokens`. The token "will expire after 1 hour",
  can be scoped to at most 500 repositories, and its permissions are set per request. Higher
  rate-limit ceiling (above). [29][30][6]
- **`gh auth token`**: "outputs the authentication token for an account on a given GitHub host".
  Flags `-h/--hostname`, `-u/--user`, `--no-refresh`. The minimum scopes for a token given to
  `gh auth login --with-token` are `repo`, `read:org` and `gist`. **The scopes that a default web
  login grants are not stated (UNVERIFIED).** [31][32]
- Every permission needed for a full survey, as a fine-grained or App permission set: **Metadata:
  read**, **Contents: read** and **Administration: read** (for classic branch protection and the
  security toggles), and **org Administration: read** (only for org-level rulesets). The
  `security_and_analysis` block additionally needs admin, owner or security-manager *role*. [2][1]

### Azure DevOps

- **PAT**: sent as HTTP Basic, base64 of `:{PAT}`. Org-scoped PATs are recommended. "Azure DevOps is
  retiring global PATs. All existing global PATs stop working on January 27, 2027." **The same page
  elsewhere says "Global PATs stop working on December 1, 2026"; the page contradicts itself.**
  Admins can restrict PAT creation, full-scoped PATs and lifetime. For Entra-backed orgs a PAT goes
  inactive without a sign-in within 90 days. [33]
- **Microsoft Entra tokens** (recommended): "Use personal access tokens sparingly, and only when
  Microsoft Entra ID isn't available." Azure DevOps OAuth is deprecated (no new registrations as of
  April 2025). [34][35]
  - Ad hoc: `az account get-access-token --resource 499b84ac-1321-427f-aa17-267ca6975798`, then
    `Authorization: Bearer …`. "Entra access tokens only last for one hour." [36]
  - Service principal or managed identity: the .NET samples use scope
    `https://app.vssps.visualstudio.com/.default`. The identity must be added explicitly to each
    org. "Azure Repos access requires **Basic** or a higher functional access level". "Each identity
    consumes a license". They "can't create PATs". "Service principals and managed identities have
    the same Azure DevOps rate limits as users." [37]
- Scopes used by a survey: `vso.code` (repos, items, trees, blobs, policies), `vso.project` (list
  projects), and `vso.advsec` (Advanced Security enablement, preview API). [10][11][20][26]

## Observations relevant to #6 and #9 (facts, not decisions)

- The ADO repository list nests `project`, and repository *names* are unique only within a project
  [13]. GitHub has no project level. A `{host}/{org}/{project}/{repo}` ID therefore has no natural
  `{project}` value on GitHub.
- On GitHub, a survey must handle `truncated: true` [3]. ADO documents no equivalent cut-off.
- On GitHub, whether a token can read classic branch protection depends on Administration: read,
  which a read-only Contents/Metadata token lacks. Rulesets and the effective rules for a branch
  don't need it [2]. On ADO, policies need the same scope as code.
- For a 100–200 repo estate on GitHub, one recursive tree call plus a handful of marker-file reads
  per repository is on the order of 10³ requests. That is within the 5,000/h REST budget, but the
  "serially instead of concurrently" advice and the 100-concurrent cap still apply [6][9]. This is
  arithmetic from documented limits, not a measurement. On ADO, cost per call is opaque until
  `X-RateLimit-Cost` is observed [18].

## Sources

1. GitHub, REST Repositories: https://docs.github.com/en/rest/repos/repos?apiVersion=2022-11-28
2. GitHub, Permissions required for fine-grained PATs: https://docs.github.com/en/rest/authentication/permissions-required-for-fine-grained-personal-access-tokens
3. GitHub, Git trees: https://docs.github.com/en/rest/git/trees?apiVersion=2022-11-28
4. GitHub, Repository contents (incl. tarball/zipball): https://docs.github.com/en/rest/repos/contents?apiVersion=2022-11-28
5. GitHub, Git blobs: https://docs.github.com/en/rest/git/blobs?apiVersion=2022-11-28
6. GitHub, REST rate limits: https://docs.github.com/en/rest/using-the-rest-api/rate-limits-for-the-rest-api?apiVersion=2022-11-28
7. GitHub, GraphQL Git objects (Tree, TreeEntry, Blob): https://docs.github.com/en/graphql/reference/git
8. GitHub, GraphQL rate and query limits: https://docs.github.com/en/graphql/overview/rate-limits-and-query-limits-for-the-graphql-api
9. GitHub, REST best practices: https://docs.github.com/en/rest/using-the-rest-api/best-practices-for-using-the-rest-api?apiVersion=2022-11-28
10. ADO, Repositories - List: https://learn.microsoft.com/en-us/rest/api/azure/devops/git/repositories/list?view=azure-devops-rest-7.1
11. ADO, Projects - List: https://learn.microsoft.com/en-us/rest/api/azure/devops/core/projects/list?view=azure-devops-rest-7.1
12. ADO, Items - List: https://learn.microsoft.com/en-us/rest/api/azure/devops/git/items/list?view=azure-devops-rest-7.1
13. ADO, Trees - Get: https://learn.microsoft.com/en-us/rest/api/azure/devops/git/trees/get?view=azure-devops-rest-7.1
14. ADO, Items - Get: https://learn.microsoft.com/en-us/rest/api/azure/devops/git/items/get?view=azure-devops-rest-7.1
15. ADO, Blobs - Get Blob: https://learn.microsoft.com/en-us/rest/api/azure/devops/git/blobs/get-blob?view=azure-devops-rest-7.1
16. ADO, Git limits: https://learn.microsoft.com/en-us/azure/devops/repos/git/limits?view=azure-devops
17. ADO, Blobs - Get Blobs Zip: https://learn.microsoft.com/en-us/rest/api/azure/devops/git/blobs/get-blobs-zip?view=azure-devops-rest-7.1
18. ADO, Rate and usage limits: https://learn.microsoft.com/en-us/azure/devops/integrate/concepts/rate-limits?view=azure-devops
19. GitHub, Branch protection: https://docs.github.com/en/rest/branches/branch-protection?apiVersion=2022-11-28
20. ADO, Git Policy Configurations - Get: https://learn.microsoft.com/en-us/rest/api/azure/devops/git/policy-configurations/get?view=azure-devops-rest-7.1
21. ADO, Policy Configurations - List: https://learn.microsoft.com/en-us/rest/api/azure/devops/policy/configurations/list?view=azure-devops-rest-7.1
22. GitHub, Repository rules: https://docs.github.com/en/rest/repos/rules?apiVersion=2022-11-28
23. GitHub, About code owners: https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/customizing-your-repository/about-code-owners
24. ADO, Branch policies: https://learn.microsoft.com/en-us/azure/devops/repos/git/branch-policies?view=azure-devops
25. ADO, Policy Types - List: https://learn.microsoft.com/en-us/rest/api/azure/devops/policy/types/list?view=azure-devops-rest-7.1
26. ADO, Advanced Security Repo Enablement - Get: https://learn.microsoft.com/en-us/rest/api/azure/devops/advancedsecurity/repo-enablement/get?view=azure-devops-rest-7.2
27. GitHub, Configuring Dependabot version updates: https://docs.github.com/en/code-security/dependabot/dependabot-version-updates/configuring-dependabot-version-updates
28. GitHub, Managing personal access tokens: https://docs.github.com/en/authentication/keeping-your-account-and-data-secure/managing-your-personal-access-tokens
29. GitHub, About authentication with a GitHub App: https://docs.github.com/en/apps/creating-github-apps/authenticating-with-a-github-app/about-authentication-with-a-github-app
30. GitHub, Generating an installation access token: https://docs.github.com/en/apps/creating-github-apps/authenticating-with-a-github-app/generating-an-installation-access-token-for-a-github-app
31. GitHub CLI, gh auth token: https://cli.github.com/manual/gh_auth_token
32. GitHub CLI, gh auth login: https://cli.github.com/manual/gh_auth_login
33. ADO, Use personal access tokens: https://learn.microsoft.com/en-us/azure/devops/organizations/accounts/use-personal-access-tokens-to-authenticate?view=azure-devops
34. ADO, Authentication guidance: https://learn.microsoft.com/en-us/azure/devops/integrate/get-started/authentication/authentication-guidance?view=azure-devops
35. ADO, Authenticate with Microsoft Entra ID: https://learn.microsoft.com/en-us/azure/devops/integrate/get-started/authentication/entra?view=azure-devops
36. ADO, Issue Entra tokens with Azure CLI: https://learn.microsoft.com/en-us/azure/devops/cli/entra-tokens?view=azure-devops
37. ADO, Service principals and managed identities: https://learn.microsoft.com/en-us/azure/devops/integrate/get-started/authentication/service-principal-managed-identity?view=azure-devops

## Not verified

- Exact *read* permission (beyond the `vso.code` scope) for ADO policy configuration endpoints.
- Whether ADO's recursive Items or Trees calls have any undocumented size or entry cap.
- Whether ADO's repository list paginates or caps results for large organizations.
- Whether ADO conditional requests (ETag) reduce TSTU cost.
- Scopes granted by a default `gh auth login` web flow.
- That ADO has no CODEOWNERS-file feature (absent from the docs read; not proven).
- The correct global-PAT cut-off date (the source page gives both 2026-12-01 and 2027-01-27).
