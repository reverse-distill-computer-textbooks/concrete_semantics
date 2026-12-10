# Appendix A · Auxiliary Definitions

Original study notes following the [author-hosted Concrete Semantics text](https://concrete-semantics.in.tum.de/concrete-semantics.pdf). The examples are schematic and use mathematical integers unless specified.

## Keep book mechanics separate from semantics
The appendix is a lookup point for supporting definitions such as variable-use sets and operations on annotated commands. If a command assigns x from y and then reads x in a test, x belongs to its written-variable set and both y and x to its read-variable set. These syntactic sets are conservative summaries, not claims that the test is reachable.

## Check an annotation transformation
Mapping each annotation from an abstract fact to its concretization should preserve the underlying command. Erase annotations on both sides of such a transformation and expect the same syntax tree. This identity is useful preparation for comparing collecting semantics and analysis output.
