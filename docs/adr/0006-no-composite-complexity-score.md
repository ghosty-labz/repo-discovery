# No composite complexity or effort score

The tool emits facts and does not reduce them to a single number. There is no `complexity: 847`
field, and no built-in effort estimate, despite estimating rewrite effort being the reason the tool
exists.

A composite score is the most-requested feature here and the most dangerous. The weights are the
entire argument, and a tool that ships weights makes that argument invisibly on the user's behalf —
after which the number gets quoted in a planning deck with an authority it has not earned. Emitting
the underlying facts and letting the consumer weight them is precisely what the document-first shape
in ADR-0001 is for.

If a number is wanted, it comes from a separate command applying a user-supplied weighting file over
an existing document, so that the weights are visibly the user's opinion rather than the tool's
claim. This is a deliberate no, recorded so that it is not later mistaken for an oversight.
