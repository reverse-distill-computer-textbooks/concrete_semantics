# Start here

Tobias Nipkow and Gerwin Klein’s *Concrete Semantics* uses Isabelle/HOL to make the moving parts of language design checkable. A language definition tells you what source syntax means. A compiler defines a translation. A preservation theorem connects the two. A program analysis has a different obligation: its answer must safely approximate what executing the program can do.

## Two ways through the guide

1. **Learn the prover first.** Start with [functions and induction](chapters/02.md), then try an [Isar proof](chapters/05.md) where the named intermediate facts explain the proof structure.
2. **Start with semantics.** Compare the derivations in [IMP](chapters/07.md), move to [compilation](chapters/08.md), then ask whether [program analyses](chapters/10.md) and [abstract interpretation](chapters/13.md) say anything that can be guaranteed for every concrete run.

The [Springer 2014 edition](https://link.springer.com/book/10.1007/978-3-319-10542-0) sets the book identity. The [authors’ PDF](https://concrete-semantics.in.tum.de/concrete-semantics.pdf) establishes the ordering and supplies numbered headings omitted from its short printed index. The companion uses editorial labels and introduces new examples.

## Lab: compile subtraction to a stack machine

Compile a literal into a push. To compile a subtraction, emit code for the left operand, then the right operand, then one subtraction instruction. At that point the **right operand is on top**. Pop it first but subtract it from the left operand. Saturating subtraction on naturals returns zero rather than a negative value. The raw machine reports stack underflow, which is different from a valid zero result.

![Execution of 10 minus the result of 8 minus 3 leaves 5 on top and 77 beneath it.](assets/stack-compiler.svg)

- [Isabelle theory and correctness argument](examples/isabelle/Stack_Compiler.thy)
- [Python implementation](examples/stack_compiler.py)
- [Rust implementation](examples/stack_compiler.rs)

The useful induction statement allows **any initial stack and any suffix of code**. Compiling an expression leaves its value on top of that stack and hands control to the suffix. The suffix can independently fail; the statement equates both executions in that case too. Choosing an empty suffix gives the standalone correctness theorem. Try proving the weaker statement first and notice where it fails to give you an induction hypothesis for the nested case.
