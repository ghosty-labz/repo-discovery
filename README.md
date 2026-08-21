# repo-discovery

Inventories the architectural footprint of a codebase, so that teams can reason about application
complexity and plan modernization work from evidence rather than recollection.

The vocabulary is in [CONTEXT.md](./CONTEXT.md), the decisions in [docs/adr](./docs/adr), and the
route from here to v1 in [docs/PLAN.md](./docs/PLAN.md). Read CONTEXT.md first; the terms are used
precisely everywhere else.

## What exists today (M1)

```
cargo run -p rd-cli -- analyze path/to/working-copy   # an Analysis Document on stdout
cargo run -p rd-cli -- schema                         # the document's JSON Schema
```

`analyze` produces a **survey-depth** Analysis Document from a local path: the Repository ID, and
every Project declared by a `.csproj` or `package.json` with a claim about whether it is deployable
and the Evidence for that claim. Nothing is parsed yet, so every other category reads `not_scanned`
rather than being absent (ADR-0005). Diagnostics go to stderr; source-level problems do not fail
the run.

The published schema is [docs/schema/analysis-document-0.1.0.json](./docs/schema/analysis-document-0.1.0.json),
generated from the types in `rd-model` and checked in as the contract of ADR-0001. Regenerate it
with `cargo run -p rd-cli -- schema > docs/schema/analysis-document-0.1.0.json`; a test fails if the
two drift.

[docs/fact-set-schema.md](./docs/fact-set-schema.md) is the Fact Set schema, written in full and
deliberately unimplemented until M5.

## Layout

| Crate | What it is |
| --- | --- |
| `rd-model` | The Analysis Document and everything in it. The compatibility contract. |
| `rd-discovery` | Project discovery and Repository ID derivation from a working copy. |
| `rd-cli` | The `rd` command line. |

## Development

```
cargo test --workspace
cargo clippy --workspace --all-targets
cargo fmt --all
```
