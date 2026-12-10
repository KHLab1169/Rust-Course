# Practice: Search with line numbers and whole words

Write search_words(query, contents) that finds lines containing query as a whole word and returns them with their line numbers.

Specification:
- Return Vec<(usize, &str)> of (line number from 1, line), borrowing the lines from contents.
- A whole word means the match is not directly preceded or followed by a letter or digit.
- Matching is case-sensitive.

Examples:
- for "to be\nor not to be\ntoday", query "to" gives [(1, "to be"), (2, "or not to be")] (not "today")

Edge cases: a word next to punctuation counts ("(to)" matches); no matches gives an empty Vec.

## Hints

- for (i, _) in line.match_indices(query) visits every position where query appears.
- Look at the character just before (line[..i].chars().last()) and just after each match; each is an Option, None at the edge of the line.
- A match is a whole word when neither neighbour is a letter or digit. Loop over contents.lines().enumerate() and push (i + 1, line).

## Explanation

Checking every match, not just the first, is what handles "concat cat". Returning &'a str slices of contents means no line is copied, and the lifetime says the results can't outlive the text.
