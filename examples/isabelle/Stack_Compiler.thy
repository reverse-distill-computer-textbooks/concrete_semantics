theory Stack_Compiler
  imports Main
begin

datatype expr = Literal nat | Subtract expr expr
datatype opcode = LoadVal nat | SubTop

fun meaning :: "expr \<Rightarrow> nat" where
  "meaning (Literal n) = n"
| "meaning (Subtract left right) = meaning left - meaning right"

fun emit :: "expr \<Rightarrow> opcode list" where
  "emit (Literal n) = [LoadVal n]"
| "emit (Subtract left right) = emit left @ emit right @ [SubTop]"

fun execute :: "opcode list \<Rightarrow> nat list \<Rightarrow> nat list option" where
  "execute [] stk = Some stk"
| "execute (LoadVal n # code) stk = execute code (n # stk)"
| "execute (SubTop # code) stk =
     (case stk of r # l # rest \<Rightarrow> execute code ((l - r) # rest) | _ \<Rightarrow> None)"

lemma emit_continuation:
  "execute (emit e @ code) stk = execute code (meaning e # stk)"
  by (induction e arbitrary: code stk) simp_all

theorem compile_correct:
  "execute (emit e) stk = Some (meaning e # stk)"
  using emit_continuation[of e "[]" stk] by simp

lemma nested_subtraction:
  "execute (emit (Subtract (Literal 10)
                   (Subtract (Literal 8) (Literal 3)))) [77] = Some [5, 77]"
  by simp

lemma stack_underflow:
  "execute [SubTop] [4] = None"
  by simp

end
