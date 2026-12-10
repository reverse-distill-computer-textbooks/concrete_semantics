# Appendix B · Symbols

Original study notes following the [author-hosted Concrete Semantics text](https://concrete-semantics.in.tum.de/concrete-semantics.pdf). The examples are schematic and use mathematical integers unless specified.

## Resolve the level of an implication
In Isabelle, the meta-level implication separates assumptions and conclusion in a rule or goal; the object-level implication is a Boolean HOL connective. A metavariable or binder shown in a proof state belongs to that presentation layer; avoid pasting a printed goal into a quoted HOL formula without identifying the syntax.

## Read updates and evaluation judgments in context
In a state update s[x↦v], the named variable changes and all others retain their old values. A transition predicate relates states or configurations, and its arrow is not necessarily the implication arrow. Check its arity and context before using a rewrite.
