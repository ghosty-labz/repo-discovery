# One document shape, in which absence is never information

A remote `survey` and a local `full` analysis produce the same document type, distinguished by a
`depth` marker rather than by separate schemas. Every finding category within it carries its own
status — `scanned`, `not_scanned`, or `failed` — so that "this repository has no message handlers"
and "we never looked for message handlers" are never the same JSON.

Two document types would force every portfolio consumer to handle two shapes forever; one type with
silently-absent fields would let a survey be misread as a completed analysis, which is the more
dangerous failure. The status marker is what makes a partial document safe to publish: it is
self-describing about its own gaps, and a `full` run cleanly supersedes a `survey` of the same
repository.

This is the same honesty rule the Finding model already applies one level down, where a Finding
carries confidence and Evidence rather than being asserted bare.

## Amendment: partial runs exit zero

Source-level problems never fail a run. Files that will not parse are recorded as failures inside
the document, which is still emitted, and the process exits zero. A non-zero exit is reserved for
tool failure — bad arguments, an unreadable path, a plugin dying during handshake.

This follows from the consumer being a machine looping over hundreds of repositories: exiting
non-zero because some files were unusual would make the tool unscriptable at precisely the scale it
exists for. The document's own status markers are how a caller learns what went wrong, which is the
same reason those markers exist at all.

## Amendment: identity is never fabricated

A repository carries a **Repository ID** of `{host}/{org}/{project}/{repo}`, taken from the source
system when surveying and from the git remote when analysing locally. When neither is available the
document carries a local-only ID, explicitly marked as such, rather than something shaped like a
canonical one.

This is the same rule as the status markers, applied to identity: a fabricated ID silently corrupts
any aggregate it enters, and nothing downstream can detect that it happened.

## Amendment: the same rule for Checks and for platform settings

In an Assessment (ADR-0009), each Check carries the same kind of status as a finding category:
`checked`, `not_checked` or `failed`. A Check whose inputs were not scanned is `not_checked`. It
never gives `not_applicable` and never silently passes. "We did not judge this" and "this passed"
are never the same JSON.

Platform settings read through the Source System become a status-marked category of the Analysis
Document like any other. Evidence has two kinds: a `file` (path and location) or a
`platform_setting` (Source System, setting path, observed value), and each kind carries the rule
that fired.
