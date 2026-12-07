# Research: tui maturity, scriptc platforms, Node SQLite access

Answers issue #2 (part of map #1). Gathered 2026-12-06 from primary sources: the npm registry,
github.com/vercel-labs/tui, github.com/vercel-labs/scriptc (docs, changelog, source), nodejs.org,
crates.io and docs.rs. Facts only. This document makes no stack decision. Anything not verified is
marked **Unverified**.

## 1. tui: version, license, cadence

| Fact | Value | Source |
| --- | --- | --- |
| Latest version | `0.2.1` (npm `latest`), published 2026-12-05 | `npm view tui` |
| Release history | `0.1.0` 2026-12-04 (a 3-file "Coming soon" placeholder), `0.2.0` 2026-12-05 01:56Z, `0.2.1` 2026-12-05 15:35Z | `npm view tui time`, `npm view tui@0.1.0` |
| First real release | `0.2.0`: "The first release of tui … tui is experimental, and its API will change before 1.0." | [CHANGELOG.md](https://github.com/vercel-labs/tui/blob/main/CHANGELOG.md) |
| License | Apache-2.0 | npm metadata, repo `LICENSE` |
| Repo | `vercel-labs/tui`, created 2026-12-05, ~514 stars, 22 forks, 6 open issues, 47 issues+PRs total at time of reading | `gh repo view`, GitHub API |
| Status label | Badge "Vercel Labs Experiment" in README | [README](https://github.com/vercel-labs/tui#readme) |
| Runtime | `engines.node >= 24`, ESM only (`"type": "module"`), zero runtime dependencies | npm metadata |
| Maintainers on npm | 2 (`ctate`, `strangle`) | npm metadata |
| Pinned compiler | Depends on `scriptc` `0.5.1` exactly (root `package.json` devDependency; package uses `@scriptc/types` 0.5.1) | repo `package.json` files |

**Registry hazard:** the npm name `tui` also carries an unrelated `1.0.0` from 2015 (basarat's
"Typed UI", repo `basarat/tui`). It is not tagged `latest`, but any range such as `tui@^1` or
`tui@>=1` resolves to that old package today. `npm view tui versions` → `0.1.0, 0.2.0, 0.2.1, 1.0.0`.

**Cadence:** two days of history. No basis yet for a release cadence.

## 2. How breaking have pre-1.0 changes been?

- **tui:** there is only one release after the first (0.2.0 → 0.2.1). Its changelog lists fixes
  only, plus one addition (`done()` on the app object from `runApp`). No breaking changes yet, but the
  sample is about 14 hours long. The project itself says the API "will change before 1.0".
- **scriptc** (which tui depends on for native binaries) is the better indicator. npm shows
  82 published versions from 2026-07-13 to 2026-12-06 (0.0.0 → 0.5.1), often several a week. Its
  [CHANGELOG](https://github.com/vercel-labs/scriptc/blob/main/CHANGELOG.md) has explicit
  "Breaking" sections at **0.2.0, 0.3.0, 0.4.0 and 0.5.0**, so every minor so far. 0.5.0's breaks
  make previously compiling code a build error. Examples: reading the result of a `void`-typed call
  (SC1090), some conditional object spreads, a variadic function value stored under a narrower
  type, and destructuring `write` from a process stream. Each scriptc upgrade can therefore refuse
  code that built before. tui pins scriptc exactly (0.5.1).
- scriptc repo: ~6.7k stars, 229 forks, 232 open issues, created 2026-07-22, Apache-2.0.

## 3. Which platforms does scriptc build single binaries for?

From [scriptc docs: Platform Support](https://github.com/vercel-labs/scriptc/blob/main/docs/content/docs/platforms.mdx):

| Target | Executable? | Notes |
| --- | --- | --- |
| macOS arm64 | Yes | macOS 14.0 minimum; needs Xcode CLT clang |
| macOS x64 | Yes | macOS 14.0 minimum. Runtime pack has **no ICU `Intl`** |
| Linux x64 (glibc ≥2.34 or musl) | Yes | musl builds are statically linked. The x64-gnu pack is the only Linux pack with ICU `Intl` |
| Linux arm64 (glibc or musl) | Yes | no ICU `Intl` |
| Windows x64 | Yes | triple `x86_64-windows-gnu`, linked with zig. **No `Intl`** (deliberately refused) |
| Windows arm64 | **No** | not listed |
| WASI Preview 1 | `.wasm` module | no sockets, processes, signals or file watching |
| iOS / Android arm64 | Library mode only | static libraries, not executables |

- The compiler itself runs on macOS 15+ (arm64/x64), Linux arm64/x64 (glibc ≥2.34 or musl) and
  Windows x64 (npm optional deps `@scriptc/cli-*`).
- Cross-compiling needs **zig** plus a per-target runtime pack (`@scriptc/runtime-<os>-<arch>`)
  at the same version as the compiler. Native builds need clang and a linker. FFI objects must
  already be built for the target.
- A program that reaches `Intl` (directly or through a dependency) on a target without
  ICU-backed `Intl` fails the build with `SC3002`.

**What scriptc can't compile** (documented under
[docs/content/limitations](https://github.com/vercel-labs/scriptc/tree/main/docs/content/limitations),
over 100 pages):
- **Node-API / V8 `.node` native addons**: "compiled programs can't load them". A package that
  requires an addon needs a JS implementation that compiles, or a replacement through native FFI
  ([native-addons.mdx](https://github.com/vercel-labs/scriptc/blob/main/docs/content/limitations/native-addons.mdx)).
- Runtime code evaluation, some dynamic imports and CommonJS `require` patterns, JSX, and a set of
  dynamic-typing patterns (untyped values, some unions, class reflection, loose equality, etc.).
  Each has its own page.
- npm package support is "partial". Packages that can't compile are reported at build time.
  `scriptc coverage` checks a dependency before you rely on it
  ([dependencies.mdx](https://github.com/vercel-labs/scriptc/blob/main/docs/content/docs/dependencies.mdx)).

**tui's own platform evidence:** tui's CI (`.github/workflows/ci.yml`) runs on `ubuntu-latest` and
`macos-latest` (native builds are on macOS). There is **no Windows job**. The tui quick-start gives
build prerequisites for Debian/Ubuntu only and doesn't mention Windows.
**Unverified:** whether tui apps (raw-mode input, signals, mouse) build and behave correctly as
Windows scriptc executables.

## 4. SQLite inside a scriptc binary

- **`better-sqlite3`: no.** It is a Node-API native addon, and scriptc cannot load `.node` addons
  (see above). **Unverified** by a build. This follows from the documented rule.
- **`node:sqlite`: yes, since scriptc 0.4.15** (2026-11-21). Changelog: "`node:sqlite` compiles,
  from `DatabaseSync` and `StatementSync` through `backup()`, user functions, aggregates, sessions,
  serialization and tag stores". It was refused as out of scope as recently as 0.0.9. The
  compatibility table
  ([`internal/compatibility/static-support/dedicated/sqlite.json`](https://github.com/vercel-labs/scriptc/blob/main/internal/compatibility/static-support/dedicated/sqlite.json))
  marks `DatabaseSync`, `StatementSync` (run/get/all/iterate…), constants, user functions,
  serialize, authorizer/extension loading, sessions, tag stores and `backup` as `supported`, each
  with test-corpus evidence.
- scriptc vendors the **SQLite 3.53.4** amalgamation, "the copy Node v24.22.1 bundles", with
  Node's compile defines (FTS3/FTS5, RTREE, SESSION, math functions …). The source says it "builds
  the same way for every target"
  ([`sqlite-inputs.mjs`](https://github.com/vercel-labs/scriptc/blob/main/packages/runtime-pack-common/scripts/sqlite-inputs.mjs)).
  It links into the runtime pack only when the program uses it.
  **Unverified:** that every runtime pack (Windows, musl) actually ships the SQLite archive. I
  didn't build per target.
- **Node side:** on Node 24 (docs for v24.23.0), `node:sqlite` is **Stability 1.2, Release
  candidate**. No flag since v22.13/v23.4, and it became a release candidate in v24.15.0. It is
  synchronous (`DatabaseSync`) and only importable as `node:sqlite`
  ([nodejs.org/docs/latest-v24.x/api/sqlite.html](https://nodejs.org/docs/latest-v24.x/api/sqlite.html)).
- **Unverified:** that a tui app *together with* `node:sqlite` builds under scriptc 0.5.1. No
  end-to-end build was run.

## 5. Behaviour without a TTY

From tui source ([`terminal.ts`](https://github.com/vercel-labs/tui/blob/main/packages/tui/src/terminal/terminal.ts),
[`app.ts`](https://github.com/vercel-labs/tui/blob/main/packages/tui/src/app/app.ts)), its tests
(`packages/tui/test/plain.test.ts`) and the
[design guide](https://github.com/vercel-labs/tui/blob/main/apps/docs/content/docs/guides/design.mdx):

- Output goes **plain** when the output stream is not a TTY **or** `TERM=dumb`
  (`plainOutput = !isTTY || TERM === "dumb"`). The check follows the stream the app draws on, not
  just stdout.
- In plain mode a **full-screen app writes only its last frame**, as text with no escapes, styles or
  trailing spaces, when it stops (including when redirected to a file). It does not animate. An
  **inline** app writes one line per update.
- `tui/prompt` prompts read **one answer per line** when stdin isn't a terminal, so piped answers
  work. Control codes in piped text are rendered as pictures, never sent as commands.
- The docs advise checking `process.stdin.isTTY` before choosing the interactive path, drawing the
  UI on stderr, and for a `--json` flag skipping the interface and writing only JSON to stdout.
- `createTestApp` runs an app with no terminal for tests (press keys, read the screen back).

## 6. Argument parsing paired with tui

- tui documents **no argument parser** and ships none. Its own `tui` CLI
  (`packages/tui/src/cli/main.ts`) hand-parses `argv`. Code search of the repo finds no use of
  `commander`, `yargs`, `citty` or `util.parseArgs`.
- What scriptc says compiles:
  - **`util.parseArgs`** (built in) "compiles statically", covering booleans, strings, short and
    clustered flags, repeats, defaults, negatives, positionals and tokens (scriptc CHANGELOG).
  - **Commander 15** "compiles statically". scriptc's own npm-dependencies guide uses commander as
    its example ("Your callback and the commander implementation both compile to native code").
- **Unverified:** what parser tui users commonly pair with it. The library is two days old, and I
  found no community pattern yet.

## 7. ratatui (Rust) by comparison

| Fact | Value | Source |
| --- | --- | --- |
| Latest | `0.30.2` (2026-06-19). 0.30.0 was 2025-12-26 | crates.io API |
| License | MIT | crates.io |
| MSRV | **1.88** for 0.30.1/0.30.2 (1.86 for 0.30.0). **This workspace pins `rust-version = "1.85"`** (`Cargo.toml`) | crates.io, repo |
| Maturity | Crate since 2023-02 (fork of `tui-rs`), ~79.6M downloads, ~23.5k stars | crates.io, GitHub |
| Breaking changes | `BREAKING-CHANGES.md` has an entry for every minor from v0.20 to v0.30, plus an upcoming v0.31. Roughly one breaking minor every 2 to 14 months | [BREAKING-CHANGES.md](https://github.com/ratatui/ratatui/blob/main/BREAKING-CHANGES.md) |
| Input | "Ratatui does not include any input handling". Events come from the backend (crossterm by default; termion, termwiz, termina also) | [docs.rs/ratatui](https://docs.rs/ratatui/latest/ratatui/) |
| Rendering | Immediate mode with intermediate buffers. Inline `Viewport` supported | docs.rs |
| Widgets | Block, BarChart, Chart, Clear, Fill, Gauge, LineGauge, List, Paragraph, Scrollbar, Sparkline, Table, Tabs, Calendar, Canvas. **No text input/textarea, dialog or tree in core** (`widgets::Input` 404s) | [docs.rs widgets](https://docs.rs/ratatui/latest/ratatui/widgets/index.html) |
| Testing | `ratatui::backend::TestBackend` exists | docs.rs |

What ratatui would give up relative to tui, going by the two projects' own documentation:
- **Built-in pieces:** tui ships input, textarea, dialog, tree, listbox, checkbox group, scroll
  area, a Markdown layout engine, prompts (`tui/prompt`), springs/transitions, fuzzy filtering, and
  key/paste/mouse handling with Unicode 17 widths. In ratatui, text input, prompts, Markdown and
  event handling come from crossterm or third-party crates. **Unverified:** which third-party
  crates would fill each gap.
- **Agent/MCP access:** `tui/agent` is an MCP server that lets an agent `snapshot` and `act` on a
  running app. ratatui has no equivalent in core. **Unverified:** whether a third-party crate
  provides one.
- **Non-TTY plain-frame output:** tui's automatic last-frame-as-text on a non-TTY is documented
  above. ratatui's docs say nothing about non-TTY behaviour, so the app handles it.
- **Same language as the engine:** none of the above applies in reverse. ratatui sits in the
  same Rust binary as the existing `rd-*` crates and uses `clap` (already a dependency), with no
  Node or scriptc toolchain. It builds for every target Rust supports, including Windows arm64, which
  scriptc does not build for.

## Summary of unverified points

1. Windows behaviour of tui apps compiled with scriptc (tui has no Windows CI).
2. An end-to-end scriptc build of tui + `node:sqlite`. Also whether every runtime pack ships SQLite.
3. better-sqlite3 failure observed in a build (inferred from the documented addon rule).
4. Community arg-parser pairing for tui (none found).
5. Third-party ratatui crates that would match tui's input, prompt, Markdown and agent features.
