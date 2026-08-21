# Findings attach to Projects, not to repositories

Every Finding belongs to exactly one **Project** — a unit declared by a build manifest, a `.csproj`
or a `package.json`. Repository-level totals are sums over Projects and never primary figures.
Each Project records whether it is deployable (has an entry point, `OutputType=Exe`, is a web
project). Finding identity follows the same structure: `{repo}/{project}/{finding-kind}/{key}`.

A flat repository-level document is the obvious design and it fails on real inputs. A .NET
repository is routinely a solution with forty project files and a TypeScript one a workspace with
fifteen packages; "213 Entry Points" across such a repository cannot say which deployable owns them,
and migration is planned per deployable, not per repository. The deployable flag exists because the
deployable is the unit that gets migrated and the library is not.

The term is **Project** rather than Module deliberately: in TypeScript an ES module is a *file*, and
a tool that parses TypeScript cannot afford that collision in its own vocabulary.
