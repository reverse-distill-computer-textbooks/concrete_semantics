# Appendix C · Theories

Original study notes following the [author-hosted Concrete Semantics text](https://concrete-semantics.in.tum.de/concrete-semantics.pdf). The examples are schematic and use mathematical integers unless specified.

**What this appendix is for.** Every definition and theorem of Part II exists as an Isabelle theory file. The book's appendix maps sections to those files; this note explains what each family of theories contains, the order in which they build on each other, and how to work with them. The theory names below are those used in the IMP theories distributed with Isabelle (the `HOL-IMP` session) and on the authors' site; files are occasionally renamed, split or added between Isabelle releases, so treat the table as a guide and the `imports` line of each file as the authority.

## Follow the section-to-theory index
Use the appendix and the [author's theories collection](https://concrete-semantics.in.tum.de/) to locate the formalization associated with a section. Start with the theory that declares the object of interest, then follow imports to its prerequisites. For example, when investigating a warning about an interval bound, inspect the interval transfer definitions before the generic interpreter's joining logic.

### What each theory covers

| Chapter | Theory files | Contents |
|---|---|---|
| [2](02.md), [4](04.md), [5](05.md) | small example theories over `Main` | functional programming, induction, logic, Isar; no IMP yet |
| [3](03.md) | `AExp` | `vname`, `val`, `state`, `aexp`, `aval`, state notation `<…>`, `asimp_const`, `plus`, `asimp` |
| [3](03.md) | `BExp` | `bexp`, `bval`, smart constructors `not`, `and`, `less`, `bsimp` |
| [3](03.md) | `ASM` | stack machine `instr`, `exec1`, `exec`, compiler `comp`, correctness |
| [4](04.md), [7](07.md) | `Star` | reflexive transitive closure `star r` of a relation, used for `→*` |
| [7](07.md) | `Com` | the command datatype `com` and its concrete syntax |
| [7](07.md) | `Big_Step` | `(c, s) ⇒ t`, rule inversion, equivalence `∼`, determinism |
| [7](07.md) | `Small_Step` | `→`, `→*`, equivalence with big-step, final configurations |
| [8](08.md) | `Compiler` (and `Compiler2`) | low-level machine with jumps, compilation of IMP, correctness; the second file adds the converse simulation direction |
| [9](09.md) | `Types` | a typed variant of IMP (ints and reals), type soundness by progress and preservation |
| [9](09.md) | `Sec_Type_Expr`, `Sec_Typing`, `Sec_TypingT` | security levels, information-flow type systems, noninterference (termination-insensitive and -sensitive) |
| [10](10.md) | `Vars` | `vars` of expressions and commands (see [Appendix A](appendix-a.md)) |
| [10](10.md) | `Def_Init_Exp`, `Def_Init`, `Def_Init_Big`, `Def_Init_Small` | definite initialisation: semantics with possibly undefined variables, the analysis, soundness for big- and small-step |
| [10](10.md) | `Sem_Equiv`, `Fold` | semantic equivalence under assumptions; constant folding and propagation |
| [10](10.md) | `Live`, `Live_True` | live-variable analysis, dead-assignment elimination, true liveness |
| [11](11.md) | `Denotational` | denotations as relations, least fixed points for `WHILE`, equivalence with big-step |
| [12](12.md) | `Hoare`, `Hoare_Examples` | Hoare logic rules and example proofs |
| [12](12.md) | `Hoare_Sound_Complete` | soundness and completeness via weakest preconditions |
| [12](12.md) | `VCG` | annotated commands with invariants, verification-condition generation, its soundness and completeness |
| [12](12.md) | `Hoare_Total` | total correctness with variants, soundness and completeness |
| [13](13.md) | `ACom` | annotated commands `'a acom`, `strip`, `annos`, `post`, `map_acom` |
| [13](13.md) | `Complete_Lattice`, `Collecting` | complete lattices; collecting semantics as a fixed point over annotated commands |
| [13](13.md) | `Abs_Int0` … `Abs_Int3` and instances such as `Abs_Int1_parity`, `Abs_Int1_const`, `Abs_Int2_ivl` | generic abstract interpreter, abstract states, parity and constant domains, intervals with backward analysis of tests, widening and narrowing |

The IMP session also contains theories for extensions and exercises (procedures with different scoping rules, a C-like language with arrays, polymorphic types and others); they are not needed for the main text.

### Dependency order

A simplified picture of the imports (each arrow means "is imported by"):

```text
Main ──► AExp ──► BExp ──► Com ──► Big_Step ──┬──► Small_Step ◄── Star
  │        │                                  ├──► Compiler ◄── Star
  │        └──► ASM                           ├──► Vars ──► Def_Init…, Live…, Fold
  │                                           ├──► Sec_…, Denotational
  │                                           └──► Hoare ──► Hoare_Examples,
  │                                                Hoare_Sound_Complete, VCG, Hoare_Total
  ├──► Star
  └──► Types (stand-alone typed IMP)
Com ──► ACom ──► Collecting (+ Complete_Lattice) ──► Abs_Int0 ──► Abs_Int1 ──► Abs_Int2 ──► Abs_Int3
```

Reading the picture as a study plan:

1. Expressions (`AExp`, `BExp`) are the foundation of everything; `ASM` is a side branch used only in chapter 3.
2. `Com` and `Big_Step` are the hub: nearly every later chapter states its main theorem relative to the big-step semantics.
3. After `Big_Step`, the chapters are largely independent branches: compiler, types, analyses, denotational semantics, Hoare logic. So once chapter 7 is done, the later chapters can largely be studied in any order.
4. Abstract interpretation is the deepest chain: annotated commands, then the collecting semantics, then a sequence of increasingly capable abstract interpreters, each file reusing the previous one.

## Reproduce with a compatible release
The author website identifies the Isabelle release for its current files. Record the release used and distinguish a missing library import from a failed proof obligation. Load one theory and verify a small lemma inside it before rebuilding the full dependency graph.

Practical workflow:

- Open the theory you care about in Isabelle/jEdit; it loads its imports automatically (the first time this can take a while for the abstract-interpretation chain).
- Use `find_theorems` to locate lemmas by pattern (e.g. `find_theorems "aval (plus _ _)"`) and `thm name` to print one.
- Add your own work in a new theory that imports the relevant file (e.g. `imports "HOL-IMP.Big_Step"` when working against the distributed session, or the plain file name when the theories are in the same directory); never edit the originals.
- If a proof breaks after an Isabelle upgrade, check first whether a lemma was renamed or a `[simp]` attribute changed, before suspecting the mathematics.

This repository's own [Isabelle example](../examples/isabelle/Stack_Compiler.thy) imports only `Main` and restates the stack-compiler argument of chapter 3 for subtraction, so it builds without the textbook theories.

## Practice

**1.** You want to prove a new lemma about live variables. Which theories must be loaded, at minimum?

**Solution.** The liveness theory and everything it imports: `AExp`, `BExp`, `Com`, `Big_Step`, `Vars`, and then `Live`. You do not need the compiler, Hoare logic or abstract-interpretation branches.

**2.** Why can chapter 12 (Hoare logic) be studied before chapter 10 (program analysis)?

**Solution.** In the dependency order both branch off from `Big_Step`; neither imports the other. Their only shared prerequisites are expressions, commands and the big-step semantics of chapters 3 and 7.

**3.** A theory fails with "Undefined constant: aval" at the first lemma. Is this a mathematical or a setup problem?

**Solution.** A setup problem: `aval` is declared in `AExp`, which the theory does not (transitively) import. Fix the `imports` line; the proof itself has not even been attempted.
