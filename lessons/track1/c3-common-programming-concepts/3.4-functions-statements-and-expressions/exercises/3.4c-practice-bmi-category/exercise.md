# Practice: BMI category

Write bmi(weight_kg, height_m) and bmi_category(weight_kg, height_m).

Specification:
- bmi returns weight divided by height squared, as an f64.
- bmi_category returns "underweight" below 18.5, "normal" from 18.5 up to but not including 25.0, "overweight" from 25.0 up to but not including 30.0, and "obese" from 30.0.
- Use if / else if / else as the final expression of the function.

Examples:
- bmi(70.0, 1.75) is about 22.86
- bmi_category(70.0, 1.75) returns "normal"

Edge cases: a BMI of exactly 25.0 is overweight.

## Hints

- Height squared is height_m * height_m; keep it in brackets.
- Check the thresholds from the smallest up with else if.
- Using < at each step makes the boundary value fall into the next category.

## Explanation

Operator precedence is the trap in bmi: without brackets, / and * run left to right. For categories, testing the boundary values themselves (18.5 and 25.0) is what proves the < versus <= choice.
