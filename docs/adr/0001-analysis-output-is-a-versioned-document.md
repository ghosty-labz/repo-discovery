# Analysis output is a versioned document, and reports are renderers over it

The tool's deliverable is a machine-readable document with a published, versioned schema. Every
human-readable report is a pure rendering of that document and may not compute or display anything
the document does not contain.

We chose this because the intended consumers are downstream — spreadsheet models, dashboards, and
agents drafting migration plans — with the human report as one view among several. The alternative,
generating a report directly and offering data export as a secondary feature, produces two code
paths that drift: the report gains a number the export lacks, and the two disagree in a meeting.

The consequence we accept: the document schema becomes the tool's hardest compatibility contract,
harder than the CLI surface. Changing it breaks consumers we cannot see.
