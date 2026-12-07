# Repo Discovery

A tool that inventories the architectural footprint of a codebase, so that teams can reason about
application complexity and plan modernization work from evidence rather than recollection.

## Language

### What we produce

**Analysis Document**:
The tool's single deliverable for one repository — a versioned, machine-readable record of what was
found. Carries a `depth` of `survey` (fetched remotely, marker files only) or `full` (working copy,
parsed). Human reports are renderings of it and never contain more than it does.
_Avoid_: report, output, result, scan

**Project**:
A unit declared by a build manifest — a `.csproj`, a `package.json`. The level everything is
attributed to: every Finding belongs to exactly one Project, and repository-level numbers are sums
over Projects rather than figures in their own right. Carries whether it is deployable.
_Avoid_: module, package, assembly, subproject (**module** especially — in TypeScript a module is a
*file*, and this tool parses TypeScript)

**Repository ID**:
The identity a repository keeps across every document about it, of the form
`{host}/{org}/{project}/{repo}`. Derived from the source system when surveying and from the git
remote when analysing locally. A repository with no usable remote gets a local-only ID, explicitly
marked as such.
_Avoid_: repo name, slug, path, URL

**Repository Profile**:
The conclusion of a `survey` — which stacks are present, which runtime generation they target, and
what the repository appears to be. The cheap answer to "what is this thing", reached without
cloning.
_Avoid_: summary, classification, fingerprint

**Archetype**:
What a repository is *for* — `web_api`, `worker`, `frontend_app`, `library`, `monolith`,
`infrastructure`. Always a set with confidences, never a single label, because real repositories
are several of these at once.
_Avoid_: type, category, kind, role

**Depth**:
How far one audit of a repository went — `survey` (read through the Source System's API: marker
files and platform settings, never cloned) or `full` (a working copy, parsed). Users may say
*light audit* and *deep audit*; the model says `survey` and `full`.
_Avoid_: mode, level, tier

**Source System**:
Where repositories live and are listed from — GitHub or Azure DevOps. Supplies the host part of a
Repository ID and the platform settings a survey can read.
_Avoid_: provider, host, remote, forge

### What we find

**Entry Point**:
An externally-triggerable unit of work — a way the outside world makes this application do
something. Carries a `kind`: `http_route`, `message_handler`, `scheduled_job`, `grpc_method`,
`cli_command`.
_Avoid_: API endpoint, controller action, route handler, action method (these are all Entry Points
of differing kinds; a controller is a *grouping* of Entry Points, not a thing we count)

**Resource**:
An external system the code talks to — a database, a message broker, a cache, a blob store, a
partner HTTP API.
_Avoid_: dependency, integration, backing service, infrastructure

**Package Dependency**:
A third-party library the code compiles or installs against.
_Avoid_: dependency, package, reference

**Finding**:
A single claim the tool makes about the codebase, always carrying a confidence and the Evidence
that produced it. A Finding is never asserted bare.
_Avoid_: result, detection, hit, match

**Evidence**:
The specific, checkable basis for a Finding — the file, the location within it, and the rule that
fired.
_Avoid_: source, proof, provenance

### What we judge

**Check**:
A rule that judges a repository — its files, its platform settings, or Findings already made about
it — and returns a Verdict. Inventory states what is there; a Check states whether that is
acceptable. Checks stand alone and are never combined into a score.
_Avoid_: rule, policy, test, lint, audit item

**Verdict**:
The outcome of one Check against one repository or Project: `pass`, `fail`, or `not_applicable`,
always with the Evidence that decided it.
_Avoid_: result, status, score, grade

### What does the finding

**Fact Set**:
The normalized, language-agnostic description of one source file — its imports, declared types and
their attributes or decorators, declared methods, call expressions, string literals, and path. The
only thing that crosses the plugin boundary. Deliberately not a syntax tree.
_Avoid_: AST, IR, parse result, model

**Frontend**:
A unit that turns the bytes of a source file into a Fact Set. One per language, not per framework.
_Avoid_: parser, language plugin, analyzer

**Framework Detector**:
A unit that reads Fact Sets and emits Findings for one framework's conventions. Scoped to a single
framework, not a language — ASP.NET MVC and ASP.NET Minimal APIs are two Detectors, not one.
_Avoid_: analyzer, parser, scanner, rule

## Deliberately not defined

**Service** is banned. In .NET it means at least three unrelated things — a DI-registered class, a
deployed process, or a bounded microservice — and a count of any of them tells a reader nothing.
Say which one you mean, using a term from this glossary or a new one.
