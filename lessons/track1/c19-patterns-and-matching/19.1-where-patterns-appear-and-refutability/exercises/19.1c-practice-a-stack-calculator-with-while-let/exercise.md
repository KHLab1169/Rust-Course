# Practice: A stack calculator with while let

Write eval_rpn(expr) that evaluates a Reverse Polish Notation expression such as "3 4 + 2 *".

Specification:
- Tokens are separated by spaces; numbers are i64; the operators are + - * /.
- Push numbers on a stack; an operator pops two values (the second popped is the left operand) and pushes the result.
- Return Some(result) if exactly one value is left, None for a malformed expression (not enough values, unknown token, leftovers, division by zero).
- Use let-else or if let to pop the operands.

Examples:
- eval_rpn("3 4 + 2 *") returns Some(14)
- eval_rpn("10 2 -") returns Some(8)

Edge cases: "" returns None; "1 +" returns None; "1 2" returns None; "4 0 /" returns None.

## Hints

- Parse numbers first; if parsing fails, the token should be an operator.
- Pop b first, then a: for "10 2 -" that gives 10 - 2.
- A slice pattern [result] matches a stack with exactly one value.

## Explanation

Patterns do the validation: the tuple let-else rejects a missing operand and the slice pattern rejects leftovers. checked_div turns division by zero into None, and ? passes it straight out.
