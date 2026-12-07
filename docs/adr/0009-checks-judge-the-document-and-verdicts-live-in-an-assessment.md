# Checks judge the Analysis Document, and Verdicts live in a separate Assessment

A **Check** reads only the Analysis Document — never the Source System, the working copy, or raw
files. Anything a Check judges must first be inventoried as a status-marked category of the
document, platform settings included. Collecting facts and judging them are separate stages.

Verdicts are not written into the Analysis Document. Applying an **Audit Profile** to an Analysis
Document produces a second versioned document, the **Assessment**, which references the Analysis
Document by Repository ID, `generated_at` and content hash, names the Profile it applied, and holds
one slot per selected Check.

We chose this because the estate is 100–200+ repositories and Checks will change far more often
than repositories are re-collected. A Check that is a pure function of a stored document can be
re-run across the whole estate offline, tested against fixture documents, and reproduced exactly
later; a Check that reaches into the world can rest its Verdict on something no document recorded,
which is the drift ADR-0001 exists to prevent. Keeping Verdicts out of the Analysis Document keeps
that document purely factual — severity is an opinion and does not belong in inventory — and lets
the same inventory be assessed again under a new Profile without being touched.

The costs we accept: a new Check sometimes needs a new fact category first, which is a schema change
to the Analysis Document; and consumers now join two documents instead of reading one.

## How a Check runs

- A Check declares the document categories it needs, and nothing else about Depth. A `survey`
  already marks `full`-only categories `not_scanned`, so "needs `full`" falls out of "needs
  `projects`"; declaring both would let them disagree.
- Each Check's slot in the Assessment mirrors `Scan<T>` (ADR-0005): `checked { verdicts }`,
  `not_checked { reason }` when a needed category is `not_scanned`, or `failed { reason }` when one
  is `failed` or the Check itself errors. "Could not look" is never a Verdict.
- Verdict outcomes are `pass`, `fail` and `not_applicable`. `not_applicable` means the Check looked
  and the rule does not apply here (no Dockerfile, so the Dockerfile Check does not apply).
- A Check declares its subject — the repository or each Project — and gives one Verdict per subject.
- A Verdict cites the facts it relied on as JSON Pointers into its Analysis Document, plus a
  one-line message. It holds no Evidence of its own: Verdict → cited fact → that fact's Evidence.
- A Verdict's confidence is the minimum confidence of the facts it cites; platform settings read
  from the Source System count as certain. An Audit Profile may filter or flag low-confidence
  Verdicts when rendering, but never drops them from the Assessment.

## Identity and versioning

A Check has a namespaced dotted ID — `rd.` for first-party Checks, the plugin's name for plugin
Checks (e.g. `rd.github.default-branch.requires-review`) — and an integer version, bumped when the
meaning of its judgement changes and not for refactors. Every Verdict records `check_id@version`,
so comparing two runs can tell "the repository changed" from "the Check changed".

## No severity in Checks

Checks carry no severity. The Audit Profile chooses which Checks run and assigns each a severity,
which the Assessment carries alongside the Verdicts. This is ADR-0006 applied to judgement: a tool
that ships severities decides what matters invisibly on the user's behalf. First-party Checks may
ship with a suggested default Profile, as a separate file the user can read and edit.
