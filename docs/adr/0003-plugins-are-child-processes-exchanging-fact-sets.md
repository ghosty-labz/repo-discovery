# Plugins are child processes exchanging Fact Sets, not syntax trees

Plugins run as child processes speaking line-delimited JSON over stdio, declaring their
capabilities in a handshake. There are two kinds: a **Frontend** turns file bytes into a **Fact
Set**, and a **Detector** turns Fact Sets into Findings. The Fact Set — imports, declared types with
their attributes or decorators, methods, call expressions, string literals, path — is the only thing
that crosses the boundary. A syntax tree never does.

Roslyn forces the mechanism. It cannot run inside a Rust process, so at least one plugin is a child
process, and a second mechanism for the others would be pure cost — hence no WASM and no dynamic
libraries. The payload follows from that: oxc's AST is arena-allocated with a lifetime bound to its
allocator and cannot cross a process boundary without full serialization, and a serialized ESTree
tree is orders of magnitude larger than the handful of facts any Detector actually reads.

The happy consequence is that Roslyn stops being a special case — it is a Frontend emitting the same
Fact Set as oxc, with better-resolved names in it. The unhappy one, which we accept: a Detector can
only see what the Fact Set schema models, so a framework needing something unmodelled requires
extending the schema rather than writing a cleverer plugin.

This refines ADR-0002. Frontends are pluggable too; what that ADR settles is that *domain findings*
are seamed by framework, not that language handling is unpluggable.

## Amendments

**Transport is not the contract.** Built-in Frontends — oxc for TypeScript — run in-process while
emitting the identical Fact Set, because spawning a subprocess to call a library already linked into
the binary buys nothing. One API, two transports; the Fact Set is what plugins are held to.

**Discovery and version compatibility.** Plugins are found in a convention directory
(`~/.repo-discovery/plugins/`) plus an explicit config override, with no registry. Each is run with
`--describe` for a handshake giving name, version, kind, Fact Set schema version, and activation
signals. The host **refuses** a plugin whose Fact Set schema major version does not match, rather
than limping along against a partial contract. First-party plugins ship in the box, because a
default install that analyses nothing is a broken product.

**Detectors see a Project at a time.** A Detector receives every Fact Set in one Project, plus the
complete file tree for that Project — *including the paths of files no Frontend parsed*, which is
what lets a filesystem-convention Detector work without a parser — followed by a `done` signal.
File-at-a-time would make real detection impossible: routes registered in one file and defined in
another, controllers inheriting routes from a base class elsewhere. Repo scope is available but must
be declared in the handshake, so a Detector needing cross-project wiring pays the memory cost
visibly while the default stays bounded on a forty-project solution.
