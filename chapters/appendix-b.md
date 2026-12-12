# Appendix B · Symbols

Original study notes following the [author-hosted Concrete Semantics text](https://concrete-semantics.in.tum.de/concrete-semantics.pdf). The examples are schematic and use mathematical integers unless specified.

**How to use this table.** Isabelle displays mathematical symbols but stores them as named tokens such as `\<Longrightarrow>`. In Isabelle/jEdit you can type the ASCII alternative (e.g. `==>`) or the token name and the editor shows the symbol. The tables below list the symbols used in these notes and in the book, how to enter them, and how to read them aloud. ASCII alternatives are given where Isabelle has a standard one; "–" means type the `\<name>` token (or use the editor's symbol palette).

## Resolve the level of an implication
In Isabelle, the meta-level implication separates assumptions and conclusion in a rule or goal; the object-level implication is a Boolean HOL connective. A metavariable or binder shown in a proof state belongs to that presentation layer; avoid pasting a printed goal into a quoted HOL formula without identifying the syntax.

### Meta-logic (rules, goals, definitions)

| Symbol | Token | ASCII | Read as |
|---|---|---|---|
| `⟹` | `\<Longrightarrow>` | `==>` | "implies" between assumptions and conclusion of a rule or goal |
| `⟦A; B⟧ ⟹ C` | `\<lbrakk>`, `\<rbrakk>` | `[| A; B |] ==> C` | "from A and B conclude C" (same as `A ⟹ B ⟹ C`) |
| `⋀x. P x` | `\<And>` | `!!x. P x` | "for an arbitrary x" (fixed variable of a goal) |
| `≡` | `\<equiv>` | `==` | "is defined as" (meta-equality in definitions and abbreviations) |

Example of the two levels: the induction rule of lists is the *meta* statement `P [] ⟹ (⋀x xs. P xs ⟹ P (x # xs)) ⟹ P xs`, whereas the HOL formula `(∀x. P x) ⟶ P a` is a term of type `bool`. A subgoal printed as `⋀x. A x ⟹ B x` corresponds to the HOL formula `∀x. A x ⟶ B x`, but it is not the same text.

### HOL logic

| Symbol | Token | ASCII | Read as |
|---|---|---|---|
| `¬` | `\<not>` | `~` | not |
| `∧` | `\<and>` | `&` | and |
| `∨` | `\<or>` | `\|` | or |
| `⟶` | `\<longrightarrow>` | `-->` | implies (HOL connective) |
| `⟷` | `\<longleftrightarrow>` | `<->` | if and only if (same as `=` on `bool`) |
| `∀x. P` | `\<forall>` | `ALL x. P` | for all x |
| `∃x. P` | `\<exists>` | `EX x. P` | there exists x |
| `∃!x. P` | `\<exists>!` | `EX! x. P` | there exists exactly one x |
| `λx. t` | `\<lambda>` | `%x. t` | the function mapping x to t |
| `≠` | `\<noteq>` | `~=` | not equal |
| `≤`, `<` | `\<le>` | `<=` | less or equal, less |
| `⇒` (in types) | `\<Rightarrow>` | `=>` | function type "to" |
| `×` (in types) | `\<times>` | `*` | product type; `(a, b)` is a pair |

Precedence reminder: `¬` binds tightest, then `∧`, `∨`, `⟶`; `=` binds tighter than all of these; quantifiers and `λ` extend as far right as possible.

### Sets, lists and functions

| Notation | Read as |
|---|---|
| `x ∈ A`, `x ∉ A` (`:`, `~:`) | x is (not) an element of A |
| `A ⊆ B` (`<=`), `A ⊂ B` (`<`) | subset, proper subset |
| `A ∪ B` (`Un`), `A ∩ B` (`Int`), `A - B` | union, intersection, difference |
| `⋃x∈A. B x` | union of all `B x` with x in A |
| `{}`, `UNIV` | empty set, set of all elements of the type |
| `{x. P x}` | the set of x such that P x |
| ``f ` A`` | image: `{f x | x ∈ A}` |
| `[]`, `x # xs`, `[a, b, c]` | empty list, cons ("x followed by xs"), list literal |
| `xs @ ys` | append |
| `xs ! n` | n-th element (from 0) |
| `[m..<n]` | `[m, m+1, …, n−1]` |
| `f(x := v)` | f updated at x with v |
| `f ∘ g` (`o`) | composition, `(f ∘ g) x = f (g x)` |
| `''abc''` | string literal (type `string`, used for variable names) |

## Read updates and evaluation judgments in context
In a state update s[x↦v], the named variable changes and all others retain their old values. A transition predicate relates states or configurations, and its arrow is not necessarily the implication arrow. Check its arity and context before using a rewrite.

In Isabelle the update is written `s(x := v)`; the notes sometimes write `s[x↦v]` in prose. Arrows are heavily overloaded, so always ask what the arguments are: a pair `(command, state)`, a program counter configuration, or two formulas.

### Semantic judgements used in Part II

| Notation | Read as | Chapter |
|---|---|---|
| `x ::= a`, `c₁;; c₂`, `SKIP`, `IF b THEN c₁ ELSE c₂`, `WHILE b DO c` | IMP commands (Isabelle concrete syntax) | [7](07.md) |
| `(c, s) ⇒ t` | "c started in s terminates in t" (big-step; here `⇒` is a relation, not the function-type arrow) | [7](07.md) |
| `(c, s) → (c', s')` | "one step from c in s to c' in s'" (small-step) | [7](07.md) |
| `→*` | zero or more steps (reflexive transitive closure, `star`) | [4](04.md), [7](07.md) |
| `c ∼ c'` (`\<sim>`) | c and c' are equivalent: same big-step behaviour from every state | [7](07.md) |
| `P ⊢ c → c'` | machine program P moves from configuration c to c' in one step | [8](08.md) |
| `Γ ⊢ a : τ`, `Γ ⊢ c` | under typing context Γ, a has type τ / c is well typed | [9](09.md) |
| `l ⊢ c` | security typing: c is well typed at security level l | [9](09.md) |
| `s = t on X` | s and t agree on all variables in X | [10](10.md) |
| `⊢ {P} c {Q}` | the Hoare triple is derivable (provable) | [12](12.md) |
| `⊨ {P} c {Q}` (`\<Turnstile>`) | the Hoare triple is valid (true in the semantics) | [12](12.md) |
| `⊢t {P} c {Q}` | total-correctness triple is derivable | [12](12.md) |
| `⊑` (`\<sqsubseteq>`) | "is below / at least as precise as" in an ordered domain (later Isabelle versions use `≤`) | [13](13.md) |
| `⊔`, `⊓` (`\<squnion>`, `\<sqinter>`) | join (least upper bound), meet | [13](13.md) |
| `⊤`, `⊥` (`\<top>`, `\<bottom>`) | top ("no information"), bottom ("unreachable") | [13](13.md) |
| `γ` | concretisation: the set of concrete values an abstract value stands for | [13](13.md) |
| `∇`, `△` (`\<nabla>`, `\<triangle>`) | widening, narrowing | [13](13.md) |

`⊢` ("turnstile") always means *derivable by rules*; `⊨` ("double turnstile") means *true in the semantics*. Soundness is `⊢ ⟹ ⊨`; completeness is `⊨ ⟹ ⊢`.

## Practice

**1.** Read aloud and give the type of the connective in `(∀x. P x) ⟶ P a` versus the rule `(⋀x. P x) ⟹ P a`.

**Solution.** The first is a HOL formula, "if P holds for all x, then P holds of a"; `⟶` has type `bool ⇒ bool ⇒ bool`. The second is a meta-level rule, "if P x can be shown for arbitrary x, conclude P a"; `⟹` is not a HOL function and the whole thing is not a `bool` term.

**2.** In `(c, s) ⇒ t` and `nat ⇒ bool`, what does each `⇒` denote?

**Solution.** In the first it is the big-step execution relation between a configuration and a final state (a predicate, i.e. a formula). In the second it is the function-type constructor. Same glyph, different syntactic categories (term level versus type level).

**3.** What is the difference between `⊢ {P} c {Q}` and `⊨ {P} c {Q}`, and what do soundness and completeness say about them?

**Solution.** `⊢` means the triple can be derived with the Hoare-logic rules; `⊨` means that every terminating execution of c from a state satisfying P ends in a state satisfying Q. Soundness: every derivable triple is valid. Completeness (relative to the assertion language): every valid triple is derivable.
