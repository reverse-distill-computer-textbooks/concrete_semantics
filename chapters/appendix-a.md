# Appendix A · Auxiliary Definitions

Original study notes following the [author-hosted Concrete Semantics text](https://concrete-semantics.in.tum.de/concrete-semantics.pdf). The examples are schematic and use mathematical integers unless specified.

**What this appendix is for.** The main chapters use a handful of small helper functions whose definitions would interrupt the story: sets of variables, notation for states, and operations on annotated commands. This note explains each helper, gives a definition in Isabelle syntax and states the facts about it that the chapters rely on. The definitions are standard reconstructions; exact constant names and argument orders in the authors' theories can differ slightly, so check the theory file when you need the precise form. Isabelle text is an *Isabelle sketch (not machine-checked here)*. The properties marked "tested" were checked with a Python model of IMP under /tmp (about 15,000 terminating random programs for the frame property, 5,000 random annotated commands for the annotation laws).

Notation used below: `aexp`, `bexp` and `aval`, `bval` from [chapter 3](03.md); IMP commands `SKIP | x ::= a | c₁;; c₂ | IF b THEN c₁ ELSE c₂ | WHILE b DO c` and big-step execution `(c, s) ⇒ t` from [chapter 7](07.md).

## Keep book mechanics separate from semantics
The appendix is a lookup point for supporting definitions such as variable-use sets and operations on annotated commands. If a command assigns x from y and then reads x in a test, x belongs to its written-variable set and both y and x to its read-variable set. These syntactic sets are conservative summaries, not claims that the test is reachable.

### Variables of expressions

```isabelle
fun vars_a :: "aexp ⇒ vname set" where       (* the theories overload one name, vars *)
  "vars_a (N n) = {}"
| "vars_a (V x) = {x}"
| "vars_a (Plus a₁ a₂) = vars_a a₁ ∪ vars_a a₂"

fun vars_b :: "bexp ⇒ vname set" where
  "vars_b (Bc v) = {}"
| "vars_b (Not b) = vars_b b"
| "vars_b (And b₁ b₂) = vars_b b₁ ∪ vars_b b₂"
| "vars_b (Less a₁ a₂) = vars_a a₁ ∪ vars_a a₂"
```

In the theories a single overloaded name `vars` is used for both (via a type class), so you read `vars a` and `vars b` without suffixes.

**Agreement lemma.** If two states agree on the variables of an expression, the expression has the same value in both:

```text
s = t on vars a  ⟹  aval a s = aval a t          (similarly for bval)
where   s = t on X   abbreviates   ∀x ∈ X. s x = t x
```

Proof: structural induction on a; the `V x` case uses `x ∈ vars (V x)`, the `Plus` case uses `vars aᵢ ⊆ vars (Plus a₁ a₂)` to pass the hypothesis to the IHs (worked in [chapter 3, problem 6](03.md#practice-problems)). This lemma is what definite initialisation and liveness analysis ([chapter 10](10.md)) lean on.

### Variables of commands

Two sets per command (names vary; here *assigned* and *read*):

```isabelle
fun lvars :: "com ⇒ vname set" where          (* variables possibly written *)
  "lvars SKIP = {}"
| "lvars (x ::= a) = {x}"
| "lvars (c₁;; c₂) = lvars c₁ ∪ lvars c₂"
| "lvars (IF b THEN c₁ ELSE c₂) = lvars c₁ ∪ lvars c₂"
| "lvars (WHILE b DO c) = lvars c"

fun rvars :: "com ⇒ vname set" where          (* variables possibly read *)
  "rvars SKIP = {}"
| "rvars (x ::= a) = vars a"
| "rvars (c₁;; c₂) = rvars c₁ ∪ rvars c₂"
| "rvars (IF b THEN c₁ ELSE c₂) = vars b ∪ rvars c₁ ∪ rvars c₂"
| "rvars (WHILE b DO c) = vars b ∪ rvars c"
```

Example (the one from the paragraph above): `x ::= V y;; IF Less (V x) (N 3) THEN SKIP ELSE SKIP` has `lvars = {x}` and `rvars = {y} ∪ {x} = {x, y}`.

**Frame property** (tested): a variable that is not assigned keeps its value.

```text
(c, s) ⇒ t  ⟹  x ∉ lvars c  ⟹  s x = t x
```

Proof sketch: rule induction on the big-step derivation. Assignment `y ::= a` changes only y, and `x ≠ y` because `x ∉ {y}`; sequencing chains the two IHs; both `IF` rules and both `WHILE` rules pass the hypothesis down because the subcommands' `lvars` are subsets.

These sets are **syntactic over-approximations**: `lvars` includes assignments in branches that never run and loop bodies that execute zero times. That is exactly what makes them safe to use in analyses: they never miss a variable.

### State notation

| Notation | Meaning |
|---|---|
| `s x` | value of variable x in state s (states are total functions `vname ⇒ val`) |
| `s(x := v)` | update: `(s(x := v)) y = (if y = x then v else s y)` |
| `<>` | the state `λx. 0` |
| `<x := 1, y := 2>` | `(<>(x := 1))(y := 2)`; later updates override earlier ones for the same variable |
| `s = t on X` | `∀x ∈ X. s x = t x` |

Two update laws used silently by `simp`: `s(x := v) x = v`, and `y ≠ x ⟹ s(x := v) y = s y`; also `s(x := s x) = s` and `s(x := v)(x := w) = s(x := w)`.

## Check an annotation transformation
Mapping each annotation from an abstract fact to its concretization should preserve the underlying command. Erase annotations on both sides of such a transformation and expect the same syntax tree. This identity is useful preparation for comparing collecting semantics and analysis output.

### Annotated commands

[Chapter 13](13.md) (abstract interpretation) and the verification-condition generator of [chapter 12](12.md) attach information to program points. An annotated command has the same shape as a command, with an annotation of type `'a` after every atomic command and at the control points of `IF` and `WHILE`:

```isabelle
datatype 'a acom =
    SKIP 'a                                   (* SKIP {P} *)
  | Assign vname aexp 'a                      (* x ::= a {P} *)
  | Seq "'a acom" "'a acom"                   (* C₁;; C₂ *)
  | If bexp 'a "'a acom" 'a "'a acom" 'a      (* IF b THEN {P₁} C₁ ELSE {P₂} C₂ {Q} *)
  | While 'a bexp 'a "'a acom" 'a             (* {I} WHILE b DO {P} C {Q} *)
```

Reading the `While` form: I annotates the loop head (the invariant in chapter 13's sense: what holds whenever the test is about to be evaluated), P the entry of the body, Q the exit. In `If`, P₁ and P₂ annotate the entries of the branches and Q the join point.

### Helper functions

```isabelle
fun strip :: "'a acom ⇒ com"            (* erase all annotations *)
fun annos :: "'a acom ⇒ 'a list"        (* all annotations, left to right *)
fun post  :: "'a acom ⇒ 'a"             (* annotation at the exit *)
fun map_acom :: "('a ⇒ 'b) ⇒ 'a acom ⇒ 'b acom"   (* apply f to every annotation *)
```

with the key equations

```text
annos (SKIP {P}) = [P]                       annos (x ::= a {P}) = [P]
annos (C₁;; C₂) = annos C₁ @ annos C₂
annos (IF b THEN {P₁} C₁ ELSE {P₂} C₂ {Q}) = P₁ # annos C₁ @ P₂ # annos C₂ @ [Q]
annos ({I} WHILE b DO {P} C {Q}) = I # P # annos C @ [Q]
post (C₁;; C₂) = post C₂      post of IF/WHILE = Q      post (SKIP {P}) = P
```

Also used: `anno C p` (the p-th annotation, `annos C ! p`) and `asize c`, the number of annotation positions of a plain command (1 for `SKIP` and assignment, sum for `;;`, sum + 3 for `IF`, body + 3 for `WHILE`).

**Laws** (all tested on random commands; each is a one-line structural induction on C):

```text
strip (map_acom f C) = strip C
annos (map_acom f C) = map f (annos C)
post (map_acom f C) = f (post C)
length (annos C) = asize (strip C)
post C = last (annos C)
```

The first law is the identity the paragraph above describes: mapping concretisation γ over an abstract analysis result gives an annotated command over sets of states with the same underlying program, so it can be compared pointwise with the collecting semantics.

**Worked example.** `c = x ::= N 1;; WHILE Less (V x) (N 5) DO x ::= Plus (V x) (N 2)`. Positions: 1 after the first assignment, then I, P, 1 after the body's assignment, Q, so `asize c = 1 + (1 + 3) = 5`. Annotated with numbers 1 to 5 in order, `annos` returns `[1, 2, 3, 4, 5]` and `post` returns 5, the loop exit.

## Practice

**1.** Compute `lvars` and `rvars` of `IF Less (V x) (V y) THEN z ::= V x ELSE WHILE Bc False DO y ::= N 0`.

**Solution.** `lvars = {z} ∪ {y} = {y, z}`; `rvars = {x, y} ∪ {x} ∪ ({} ∪ {}) = {x, y}`. Note y counts as possibly written although the loop body can never run: the sets are syntactic.

**2.** Why is the frame property stated with `x ∉ lvars c` rather than "x is not assigned during this run"?

**Solution.** `lvars` is computable from the program text alone and the property then holds for every run, so analyses and proofs can use it without knowing the execution. The run-dependent version would be stronger but not checkable statically.

**3.** Give `asize` of `IF b THEN SKIP ELSE (x ::= N 1;; y ::= N 2)` and list the annotation positions.

**Solution.** `1 + (1 + 1) + 3 = 6`: P₁, the SKIP's annotation, P₂, the two assignments' annotations, and Q.
