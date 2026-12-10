import unittest
from itertools import product

from examples.stack_compiler import Literal, Subtract, emit, execute, meaning


def terms(depth):
    smaller = terms(depth - 1) if depth else []
    return [Literal(0), Literal(3), Literal(10)] + [
        Subtract(l, r) for l, r in product(smaller, repeat=2)
    ]


class CompilerTests(unittest.TestCase):
    def test_continuations_and_stacks(self):
        cases = terms(2)
        self.assertEqual(len(cases), 147)
        for expr, stack, suffix in product(
            cases, ((), (2,), (77,), (2, 8)), ([], [2, None], [None])
        ):
            self.assertEqual(execute(emit(expr) + suffix, stack),
                             execute(suffix, (meaning(expr), *stack)))

    def test_operand_order_and_underflow(self):
        e = Subtract(Literal(10), Subtract(Literal(8), Literal(3)))
        self.assertEqual(execute(emit(e), [77]), (5, 77))
        self.assertIsNone(execute([None], [4]))
