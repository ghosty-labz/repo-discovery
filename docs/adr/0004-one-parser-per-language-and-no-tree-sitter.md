# One parser per language: oxc for TypeScript, Roslyn for C#, no tree-sitter

TypeScript and JavaScript are parsed by oxc, which is a Rust crate and runs in-process. C# is parsed
by Roslyn via a Frontend plugin, defaulting to syntax-only parsing (`CSharpSyntaxTree.ParseText`)
with semantic analysis (`MSBuildWorkspace` plus a NuGet restore) available behind an explicit
opt-in that is allowed to fail loudly and degrade back to syntax-only. There is no third parser.

Semantic analysis is not the default because it requires a matching SDK, a successful restore, and
network access — and the repositories where those fail are precisely the legacy ones most worth
measuring. Syntax-only Roslyn needs none of them and is the reference C# parser, which is what
retires tree-sitter: a community grammar that is strictly worse than Roslyn on C# and strictly
worse than oxc on TypeScript earns nothing by existing.

The price we accept is that .NET analysis requires a .NET runtime on the machine. If that ever
becomes untenable, tree-sitter returns as a degraded fallback Frontend rather than as a peer.
