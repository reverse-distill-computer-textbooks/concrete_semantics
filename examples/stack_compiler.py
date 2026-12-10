"""Subtraction expressions, a separate compiler, and a partial stack machine."""
from __future__ import annotations
from dataclasses import dataclass
from collections.abc import Iterable


@dataclass(frozen=True)
class Literal:
    value: int

    def __post_init__(self) -> None:
        if self.value < 0:
            raise ValueError("literal must be a natural number")


@dataclass(frozen=True)
class Subtract:
    left: Expr
    right: Expr


Expr = Literal | Subtract
# A natural number is an instruction to push it; None means subtract.
Opcode = int | None


def meaning(e: Expr) -> int:
    if isinstance(e, Literal):
        return e.value
    return max(0, meaning(e.left) - meaning(e.right))


def emit(e: Expr) -> list[Opcode]:
    code: list[Opcode] = []

    def visit(node: Expr) -> None:
        if isinstance(node, Literal):
            code.append(node.value)
        else:
            visit(node.left)
            visit(node.right)
            code.append(None)

    visit(e)
    return code


def execute(code: Iterable[Opcode], initial: Iterable[int]) -> tuple[int, ...] | None:
    # Public stack order is top first, matching the Isabelle list.
    stack = list(reversed(tuple(initial)))
    for step in code:
        if step is not None:
            stack.append(step)
        else:
            if len(stack) < 2:
                return None
            right, left = stack.pop(), stack.pop()
            stack.append(max(0, left - right))
    return tuple(reversed(stack))


if __name__ == "__main__":
    e = Subtract(Literal(10), Subtract(Literal(8), Literal(3)))
    result = execute(emit(e), [77])
    assert result == (meaning(e), 77)
    print(*result)
