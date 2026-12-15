# Filter by name

Write five tiny tests named add_one, add_two, sub_one, mul_two and div_by_zero_panics. Run only the add tests, then only div_by_zero_panics by its full name.

## Hints

- cargo test add runs every test whose name contains add.
- The full name includes the module, tests::div_by_zero_panics, and --exact makes it match exactly.
- Use should_panic for the division test. Divide by std::hint::black_box(0): with a plain 0, even in a variable, the compiler sees the panic coming and refuses to build (the unconditional_panic lint).

## Explanation

Good test names make filtering useful, so name tests after the behaviour they check. black_box stops the compiler from noticing the division by zero at compile time, which would otherwise be a compile error.

## Checklist

- Write five tiny tests named add_one, add_two, sub_one, mul_two and div_by_zero_panics
- The add run reports two tests, and the --exact run reports one
- div_by_zero_panics uses should_panic
- Run only the add tests, then only div_by_zero_panics by its full name
- cargo build shows no warnings
- cargo clippy has nothing to report
