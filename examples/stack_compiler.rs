#[derive(Clone)]
enum Expr { Literal(u32), Subtract(Box<Expr>, Box<Expr>) }
use Expr::*;
#[derive(Clone, Copy)]
enum Op { LoadVal(u32), SubTop }
use Op::*;

fn sub(l: Expr, r: Expr) -> Expr { Subtract(Box::new(l), Box::new(r)) }

fn meaning(e: &Expr) -> u32 {
    match e { Literal(n) => *n, Subtract(l, r) => meaning(l).saturating_sub(meaning(r)) }
}

fn emit(e: &Expr) -> Vec<Op> {
    fn visit(e: &Expr, code: &mut Vec<Op>) {
        match e {
            Literal(n) => code.push(LoadVal(*n)),
            Subtract(l, r) => {
                visit(l, code);
                visit(r, code);
                code.push(SubTop);
            }
        }
    }
    let mut code = vec![];
    visit(e, &mut code);
    code
}

fn execute(code: &[Op], initial: &[u32]) -> Option<Vec<u32>> {
    let mut stack: Vec<_> = initial.iter().rev().copied().collect();
    for &op in code {
        match op {
            LoadVal(n) => stack.push(n),
            SubTop => {
                let r = stack.pop()?;
                let l = stack.pop()?;
                stack.push(l.saturating_sub(r));
            }
        }
    }
    stack.reverse();
    Some(stack)
}

fn main() {
    let e = sub(Literal(10), sub(Literal(8), Literal(3)));
    let result = execute(&emit(&e), &[77]).expect("compiler output");
    assert_eq!(result, [meaning(&e), 77]);
    for (i, n) in result.iter().enumerate() {
        if i != 0 { print!(" "); }
        print!("{n}");
    }
    println!();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn terms(depth: usize) -> Vec<Expr> {
        let mut out = vec![Literal(0), Literal(3), Literal(10)];
        if depth > 0 {
            let smaller = terms(depth - 1);
            for l in &smaller {
                for r in &smaller { out.push(sub(l.clone(), r.clone())); }
            }
        }
        out
    }

    #[test]
    fn continuations_and_stacks() {
        let cases = terms(2);
        assert_eq!(cases.len(), 147);
        let stacks: &[&[u32]] = &[&[], &[2], &[77], &[2, 8]];
        let suffixes: &[&[Op]] = &[&[], &[LoadVal(2), SubTop], &[SubTop]];
        for e in cases {
            for &stk in stacks {
                for &suffix in suffixes {
                    let mut emitted = emit(&e);
                    emitted.extend_from_slice(suffix);
                    let start = [&[meaning(&e)], stk].concat();
                    assert_eq!(execute(&emitted, stk), execute(suffix, &start));
                }
            }
        }
    }

    #[test]
    fn operand_order_and_underflow() {
        let e = sub(Literal(10), sub(Literal(8), Literal(3)));
        assert_eq!(execute(&emit(&e), &[77]), Some(vec![5,77]));
        assert_eq!(execute(&[SubTop], &[4]), None);
    }
}
