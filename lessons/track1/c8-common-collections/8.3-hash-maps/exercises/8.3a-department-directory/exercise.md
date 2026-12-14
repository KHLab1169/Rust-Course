# Department directory

Build the book's exercise: read commands like "Add Sally to Engineering", store people per department, and list each department with its people sorted alphabetically.

Specification:
- build(commands: &[&str]) -> HashMap<String, Vec<String>> maps each department to the people added to it. Commands that don't have the form "Add NAME to DEPARTMENT" are ignored.
- listing(dir) -> Vec<String> returns one line per department, departments in alphabetical order, in the form "Engineering: Bob, Sally", with the people sorted too.
- main is written for you: it builds a directory and prints its listing.

Examples:
- For ["Add Sally to Engineering", "Add Amir to Sales", "Add Bob to Engineering"], listing returns ["Engineering: Bob, Sally", "Sales: Amir"].

Edge cases: no commands give an empty map and no lines; "Remove Sally from Sales" is ignored.

## Hints

- Split a command into words with split_whitespace().collect(), then match the slice: if let ["Add", name, "to", dept] = words.as_slice().
- dir.entry(dept.to_string()).or_default().push(name.to_string()) creates the department the first time.
- A HashMap has no order: collect its keys into a Vec and sort it, and sort a copy of each list of people. people.join(", ") builds the line.

## Explanation

entry(...).or_default() does "find it, or start an empty list" in one step. Sorting at the end, when listing, keeps build simple, and a HashMap's order changes from run to run, so anything shown to people should be sorted first.
