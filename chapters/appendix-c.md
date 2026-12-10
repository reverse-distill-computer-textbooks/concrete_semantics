# Appendix C · Theories

Original study notes following the [author-hosted Concrete Semantics text](https://concrete-semantics.in.tum.de/concrete-semantics.pdf). The examples are schematic and use mathematical integers unless specified.

## Follow the section-to-theory index
Use the appendix and the [author's theories collection](https://concrete-semantics.in.tum.de/) to locate the formalization associated with a section. Start with the theory that declares the object of interest, then follow imports to its prerequisites. For example, when investigating a warning about an interval bound, inspect the interval transfer definitions before the generic interpreter's joining logic.

## Reproduce with a compatible release
The author website identifies the Isabelle release for its current files. Record the release used and distinguish a missing library import from a failed proof obligation. Load one theory and verify a small lemma inside it before rebuilding the full dependency graph.
