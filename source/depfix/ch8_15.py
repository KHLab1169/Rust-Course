"""Dependency order, chapters 8-15 practice: no closures or iterator adapters before chapter 13."""
import sys, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from specedit import set_args, get_args, ARGS
import ast
F2, F3 = "rs_practice2.py", "rs_practice3.py"


def cur(f, lid, title, name):
    t, call = get_args(f, lid, title)
    return ast.literal_eval(call.args[ARGS.index(name)])


# 8.2 ------------------------------------------------------------------
set_args(F2, "8.2", "Acronyms and safe truncation",
    solution='''pub fn acronym(phrase: &str) -> String {
    let mut out = String::new();
    for word in phrase.split([' ', '-']) {
        for c in word.chars() {
            if c.is_alphabetic() {
                for up in c.to_uppercase() {
                    out.push(up);
                }
                break; // only the first letter of each word
            }
        }
    }
    out
}

pub fn truncate_chars(s: &str, n: usize) -> String {
    if s.chars().count() <= n {
        return s.to_string();
    }
    let mut out = String::new();
    for c in s.chars().take(n) {
        out.push(c);
    }
    out.push('…');
    out
}
''',
    bad=[(".split([' ', '-'])", ".split(' ')"), ("if s.chars().count() <= n {", "if s.len() <= n {")],
    hints=["split accepts several separators: phrase.split([' ', '-']) gives the words one by one.",
           "In each word, loop over chars() and stop with break at the first c.is_alphabetic(), so a leading ( is skipped.",
           "c.to_uppercase() can give more than one character, so push each one. Count and take characters with chars(), not bytes: é is two bytes."])

# 8.3 ------------------------------------------------------------------
p = cur(F2, "8.3", "Word frequencies", "prompt")
p = p.replace("strip punctuation from the start and end of each word with trim_matches and char::is_alphanumeric. Skip words that become empty.",
              "keep only the letters and digits of each word (c.is_alphanumeric()), so \"cat.\" counts as \"cat\". Skip words that become empty.")
set_args(F2, "8.3", "Word frequencies", prompt=p,
    solution='''use std::collections::HashMap;

pub fn word_counts(text: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for word in text.split_whitespace() {
        let mut clean = String::new();
        for c in word.chars() {
            if c.is_alphanumeric() {
                clean.push(c);
            }
        }
        let word = clean.to_lowercase();
        if !word.is_empty() {
            *counts.entry(word).or_insert(0) += 1;
        }
    }
    counts
}

pub fn top_word(text: &str) -> Option<String> {
    let mut best: Option<(String, usize)> = None;
    for (word, count) in word_counts(text) {
        let better = match &best {
            None => true,
            Some((best_word, best_count)) => count > *best_count || (count == *best_count && word < *best_word),
        };
        if better {
            best = Some((word, count));
        }
    }
    match best {
        Some((word, _)) => Some(word),
        None => None,
    }
}
''',
    bad=[(".to_lowercase();", ".to_string();"), ("word < *best_word", "word > *best_word")],
    hints=["entry(word).or_insert(0) gives a mutable count to add to.",
           "Build a clean copy of each word by pushing only the characters where c.is_alphanumeric() is true.",
           "For top_word, walk the counts keeping the best (word, count) so far in an Option; a tie goes to the word that is smaller with <."])

# 9.1 ------------------------------------------------------------------
set_args(F2, "9.1", "Panics for bugs",
    solution='''pub fn percent(part: u32, whole: u32) -> u32 {
    if whole == 0 {
        panic!("whole must not be zero");
    }
    if part > whole {
        panic!("part is larger than whole: {part} > {whole}");
    }
    part * 100 / whole
}
''',
    bad=[('    if part > whole {\n        panic!("part is larger than whole: {part} > {whole}");\n    }\n', ''), ('panic!("whole must not be zero");', 'panic!("division by zero");')],
    hints=['panic!("message") stops the program with that message; it takes {} placeholders like println!.',
           "Check the inputs first with if, then compute.",
           "The tests only need the expected words to appear somewhere in the panic message."])

# 9.2 ------------------------------------------------------------------
p = cur(F2, "9.2", "Errors with Result and ?", "prompt")
p = p.replace("- Use map_err and ? rather than match for the error.",
              "- Write a helper parse_line(n, line) -> Result<i64, String> that uses match on parse, and call it with ? from sum_lines.")
set_args(F2, "9.2", "Errors with Result and ?", prompt=p,
    starter='''pub fn parse_line(n: usize, line: &str) -> Result<i64, String> {
    todo!()
}

pub fn sum_lines(text: &str) -> Result<i64, String> {
    todo!()
}
''',
    solution='''pub fn parse_line(n: usize, line: &str) -> Result<i64, String> {
    match line.parse() {
        Ok(value) => Ok(value),
        Err(_) => Err(format!("line {n}: '{line}' is not a number")),
    }
}

pub fn sum_lines(text: &str) -> Result<i64, String> {
    let mut total = 0;
    for (i, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        total += parse_line(i + 1, line)?;
    }
    Ok(total)
}
''',
    bad=[("parse_line(i + 1, line)", "parse_line(i, line)"), ("        if line.is_empty() {\n            continue;\n        }\n", "")],
    hints=["text.lines().enumerate() gives (index, line) with the index from 0, so the line number is i + 1.",
           "In parse_line, match on line.parse(): Ok(value) => Ok(value), Err(_) => Err(format!(...)).",
           "In sum_lines, parse_line(i + 1, line)? gives the number, or returns the error from sum_lines straight away."],
    explain="The helper turns parse's error into a message a person can act on, and ? keeps sum_lines short: each line either adds its number or ends the function with that message. Counting blank lines in N, even though they are skipped, keeps the number matching what an editor shows.")

# 10.2 -----------------------------------------------------------------
for name in ("prompt", "starter", "solution"):
    v = cur(F2, "10.2", "Traits with default methods", name)
    v = v.replace("total_area(shapes: &[&dyn Shape]) -> f64 adds up the areas.", "total_area(a: &impl Shape, b: &impl Shape) -> f64 adds up the areas of any two shapes.")
    v = v.replace("Edge cases: total_area(&[]) is 0.0.", "Edge cases: the two shapes can be the same kind, or the same value twice.")
    v = v.replace("pub fn total_area(shapes: &[&dyn Shape]) -> f64 {\n    shapes.iter().map(|s| s.area()).sum()", "pub fn total_area(a: &impl Shape, b: &impl Shape) -> f64 {\n    a.area() + b.area()")
    v = v.replace("pub fn total_area(shapes: &[&dyn Shape]) -> f64 {", "pub fn total_area(a: &impl Shape, b: &impl Shape) -> f64 {")
    set_args(F2, "10.2", "Traits with default methods", **{name: v})
cs = cur(F2, "10.2", "Traits with default methods", "cases")
cs = [(n, b.replace("let t = total_area(&[&c, &s]);", "let t = total_area(&c, &s);").replace("\nassert_eq!(total_area(&[]), 0.0);", "\nassert_eq!(total_area(&s, &s), 18.0);")) for n, b in cs]
set_args(F2, "10.2", "Traits with default methods", cases=cs)

# 10.4 -----------------------------------------------------------------
sol = cur(F2, "10.4", "A summary of anything printable", "solution")
sol = sol.replace("    let shown: Vec<String> = items.iter().take(max).map(|i| i.to_string()).collect();\n",
                  "    let mut shown: Vec<String> = Vec::new();\n    for item in items.iter().take(max) {\n        shown.push(item.to_string());\n    }\n")
set_args(F2, "10.4", "A summary of anything printable", solution=sol,
         hints=["T: Display lets you call to_string() on every item.", "for item in items.iter().take(max) never goes past the end of the slice; push each item.to_string() into a Vec.", "Matching on (shown.is_empty(), hidden) covers the three shapes of the answer."])

# 11.2 -----------------------------------------------------------------
sol = cur(F2, "11.2", "Results in tests and precise panics", "solution")
sol = sol.replace('    let n: u64 = text.parse().map_err(|_| format!("not a number: {text}"))?;\n',
                  '    let n: u64 = match text.parse() {\n        Ok(n) => n,\n        Err(_) => return Err(format!("not a number: {text}")),\n    };\n')
set_args(F2, "11.2", "Results in tests and precise panics", solution=sol,
         bad=[("let n: u64 = match text.parse()", "let n: u16 = match text.parse()"), ('assert!(v >= 0, "volume must not be negative");', "let v = v.max(0);")])

# 12.1 -----------------------------------------------------------------
sol = cur(F3, "12.1", "Build a Config from arguments", "solution")
sol = sol.replace('''        let ignore_case = match args.get(3).map(String::as_str) {
            None => false,
            Some("-i") => true,
            Some(other) => return Err(format!("unknown option: {other}")),
        };''', '''        let ignore_case = match args.get(3) {
            None => false,
            Some(option) => {
                if option == "-i" {
                    true
                } else {
                    return Err(format!("unknown option: {option}"));
                }
            }
        };''')
set_args(F3, "12.1", "Build a Config from arguments", solution=sol,
         bad=[("if args.len() < 3 {", "if args.len() < 2 {"), ('return Err(format!("unknown option: {option}"));', "false")],
         hints=["args[0] is the program name, so the query is args[1].", "args.get(3) is None when there is no option, and Some(option) when there is.",
                'Inside Some(option), compare with if option == "-i"; anything else is an error.'])

# 12.2 -----------------------------------------------------------------
set_args(F3, "12.2", "Run returns errors instead of exiting",
    prompt="Write run(config) that reads the file and returns the matching lines, giving back an error instead of exiting.\n\n"
           "Specification:\n- Config has query: String and file_path: String.\n- Read the file with fs::read_to_string(&config.file_path).\n"
           "- On success return Ok(lines) with every line that contains the query, as owned Strings.\n- If reading fails with error E, return Err(\"could not read FILE: E\").\n\n"
           "Examples:\n- for a file holding \"a cat\\na dog\", query \"cat\" gives Ok(vec![\"a cat\"])\n\n"
           "Edge cases: no matching lines is Ok(vec![]), not an error.",
    starter='''use std::fs;

pub struct Config {
    pub query: String,
    pub file_path: String,
}

pub fn run(config: &Config) -> Result<Vec<String>, String> {
    todo!()
}
''',
    solution='''use std::fs;

pub struct Config {
    pub query: String,
    pub file_path: String,
}

pub fn run(config: &Config) -> Result<Vec<String>, String> {
    let contents = match fs::read_to_string(&config.file_path) {
        Ok(text) => text,
        Err(e) => return Err(format!("could not read {}: {e}", config.file_path)),
    };
    let mut found = Vec::new();
    for line in contents.lines() {
        if line.contains(&config.query) {
            found.push(line.to_string());
        }
    }
    Ok(found)
}
''',
    cases=[("Finds lines", 'let path = std::env::temp_dir().join("rs_course_12_2_pets.txt");\nstd::fs::write(&path, "a cat\\na dog\\ncatalogue").unwrap();\nlet c = Config { query: "cat".into(), file_path: path.to_string_lossy().into_owned() };\nassert_eq!(run(&c), Ok(vec!["a cat".to_string(), "catalogue".to_string()]));'),
           ("Read error", 'let c = Config { query: "x".into(), file_path: "/no/such/dir/missing.txt".into() };\nlet out = run(&c);\nassert!(matches!(&out, Err(m) if m.starts_with("could not read /no/such/dir/missing.txt: ")), "run gave {out:?}");'),
           ("No matches", 'let path = std::env::temp_dir().join("rs_course_12_2_ab.txt");\nstd::fs::write(&path, "a\\nb").unwrap();\nlet c = Config { query: "zebra".into(), file_path: path.to_string_lossy().into_owned() };\nassert_eq!(run(&c), Ok(vec![]));')],
    bad=[("line.contains(&config.query)", "line.starts_with(&config.query)"), ('format!("could not read {}: {e}", config.file_path)', 'format!("could not read: {e}")')],
    hints=["fs::read_to_string(&config.file_path) gives a Result: match on it.",
           'On Err(e), return Err(format!("could not read {}: {e}", config.file_path)) instead of exiting.',
           "Loop over contents.lines() and push each matching line as an owned String with line.to_string()."],
    explain="Returning the error lets main decide what to do (print it and exit with a status code), and lets tests check the failure without the process ending. Owned Strings in the result mean the lines outlive the file contents read inside run.")

# 12.3 -----------------------------------------------------------------
set_args(F3, "12.3", "Search with line numbers and whole words",
    solution='''fn has_word(line: &str, query: &str) -> bool {
    for (i, _) in line.match_indices(query) {
        let before = line[..i].chars().last();
        let after = line[i + query.len()..].chars().next();
        let starts_word = match before {
            Some(c) => !c.is_alphanumeric(),
            None => true,
        };
        let ends_word = match after {
            Some(c) => !c.is_alphanumeric(),
            None => true,
        };
        if starts_word && ends_word {
            return true;
        }
    }
    false
}

pub fn search_words<'a>(query: &str, contents: &'a str) -> Vec<(usize, &'a str)> {
    let mut found = Vec::new();
    for (i, line) in contents.lines().enumerate() {
        if has_word(line, query) {
            found.push((i + 1, line));
        }
    }
    found
}
''',
    bad=[("if starts_word && ends_word {", "if starts_word {"), ("found.push((i + 1, line));", "found.push((i, line));")],
    hints=["for (i, _) in line.match_indices(query) visits every position where query appears.",
           "Look at the character just before (line[..i].chars().last()) and just after each match; each is an Option, None at the edge of the line.",
           "A match is a whole word when neither neighbour is a letter or digit. Loop over contents.lines().enumerate() and push (i + 1, line)."])

# 12.4 -----------------------------------------------------------------
set_args(F3, "12.4", "Settings from flags and environment",
    solution='''use std::collections::HashMap;

pub fn ignore_case(args: &[&str], env: &HashMap<String, String>) -> bool {
    let mut from_flag = None;
    for arg in args {
        if *arg == "--ignore-case" {
            from_flag = Some(true);
        }
        if *arg == "--case-sensitive" {
            from_flag = Some(false);
        }
    }
    match from_flag {
        Some(on) => on,
        None => match env.get("IGNORE_CASE") {
            Some(v) => v != "0" && !v.is_empty(),
            None => false,
        },
    }
}
''',
    bad=[('        if *arg == "--case-sensitive" {\n            from_flag = Some(false);\n        }\n', ''), ('v != "0" && !v.is_empty()', '!v.is_empty()')],
    hints=["Walk every argument and remember the latest flag in an Option<bool>: a later flag simply overwrites an earlier one.",
           "If a flag was found, it decides. Otherwise look at env.get(\"IGNORE_CASE\"), which is an Option.",
           'Some(v) is on unless v is "0" or empty; None is off.'])

# 13.1 -----------------------------------------------------------------
sol = cur(F3, "13.1", "Closures that capture and compose", "solution")
sol = sol.replace("pub fn apply_n(f: impl Fn(i32) -> i32, x: i32, times: u32) -> i32 {\n    (0..times).fold(x, |acc, _| f(acc))",
                  "pub fn apply_n(f: impl Fn(i32) -> i32, x: i32, times: u32) -> i32 {\n    let mut value = x;\n    for _ in 0..times {\n        value = f(value);\n    }\n    value")
h = cur(F3, "13.1", "Closures that capture and compose", "hints")
h = [x.replace("fold carries a value through a loop: start with x and apply f each time.", "apply_n is a plain loop: start with x and replace it with f(value) times times.") for x in h]
set_args(F3, "13.1", "Closures that capture and compose", solution=sol, hints=h,
         bad=[("move |x| g(f(x))", "move |x| f(g(x))"), ("for _ in 0..times {", "for _ in 1..times {")])

# 15.2 -----------------------------------------------------------------
GUARD_S = '''use std::ops::Deref;

pub struct Guard<'a> {
    name: String,
    log: &'a mut Vec<String>,
}

impl<'a> Guard<'a> {
    pub fn new(name: &str, log: &'a mut Vec<String>) -> Guard<'a> {
        todo!()
    }
}

impl Drop for Guard<'_> {
    fn drop(&mut self) {
        todo!()
    }
}

pub struct Name(pub String);

impl Deref for Name {
    type Target = str;

    fn deref(&self) -> &str {
        todo!()
    }
}
'''
GUARD = GUARD_S.replace('''    pub fn new(name: &str, log: &'a mut Vec<String>) -> Guard<'a> {
        todo!()''', '''    pub fn new(name: &str, log: &'a mut Vec<String>) -> Guard<'a> {
        log.push(format!("start {name}"));
        Guard { name: name.to_string(), log }''').replace('''    fn drop(&mut self) {
        todo!()''', '''    fn drop(&mut self) {
        self.log.push(format!("end {}", self.name));''').replace('''    fn deref(&self) -> &str {
        todo!()''', '''    fn deref(&self) -> &str {
        &self.0''')
p = cur(F3, "15.2", "Drop guards and Deref", "prompt")
p = (p.replace("takes a name and an Rc<RefCell<Vec<String>>>, pushes", "takes a name and a log borrowed as &mut Vec<String>, pushes")
      .replace("- creating guards a then b inside one block gives the log start a, start b, end b, end a", "- a guard a created inside a block gives the log start a, end a once the block ends"))
set_args(F3, "15.2", "Drop guards and Deref", prompt=p, starter=GUARD_S, solution=GUARD,
    cases=[("Ends with its scope", 'let mut log = Vec::new();\n{\n    let _a = Guard::new("a", &mut log);\n}\nlog.push("after".to_string());\nassert_eq!(log, vec!["start a", "end a", "after"]);'),
           ("One after another", 'let mut log = Vec::new();\n{\n    let _a = Guard::new("a", &mut log);\n}\n{\n    let _b = Guard::new("b", &mut log);\n}\nassert_eq!(log, vec!["start a", "end a", "start b", "end b"]);'),
           ("Early drop", 'let mut log = Vec::new();\nlet g = Guard::new("x", &mut log);\ndrop(g);\nlog.push("after".to_string());\nassert_eq!(log, vec!["start x", "end x", "after"]);'),
           ("Deref to str", 'let n = Name("Ferris".to_string());\nassert_eq!(n.len(), 6);\nassert!(n.starts_with("Fer"));\nassert_eq!(n.to_uppercase(), "FERRIS");')],
    bad=[('self.log.push(format!("end {}", self.name));', 'self.log.push(format!("start {}", self.name));'), ('log.push(format!("start {name}"));\n', '')],
    hints=['Push "start NAME" in new, before building the Guard. The guard keeps the &mut borrow of the log, so nothing else can touch the log while the guard is alive.',
           "Drop::drop runs automatically when the value goes out of scope, or when you pass it to drop(guard).",
           "deref returns &self.0, which turns &String into &str."])
print("ch8-15 specs edited")

# clippy-clean versions (no lint may point the learner at ? or Option::map before their lessons)
sol = cur(F2, "8.3", "Word frequencies", "solution")
sol = sol[:sol.index("pub fn top_word")] + '''pub fn top_word(text: &str) -> Option<String> {
    let mut best_word: Option<String> = None;
    let mut best_count = 0;
    for (word, count) in word_counts(text) {
        let better = match &best_word {
            None => true,
            Some(best) => count > best_count || (count == best_count && word < *best),
        };
        if better {
            best_word = Some(word);
            best_count = count;
        }
    }
    best_word
}
'''
set_args(F2, "8.3", "Word frequencies", solution=sol, bad=[(".to_lowercase();", ".to_string();"), ("word < *best", "word > *best")],
         hints=["entry(word).or_insert(0) gives a mutable count to add to.",
                "Build a clean copy of each word by pushing only the characters where c.is_alphanumeric() is true.",
                "For top_word, walk the counts keeping the best word so far (an Option<String>, None at first) and its count; a tie goes to the word that is smaller with <."])

# 6.2c: an ok flag instead of an early return, so clippy doesn't suggest ? (lesson 9.2)
sol = cur(F2, "6.2", "Roman numerals", "solution")
sol = sol[:sol.index("fn roman_to_int")] + '''fn roman_to_int(s: &str) -> Option<u32> {
    let mut ok = !s.is_empty(); // an empty string is not a numeral
    let mut total = 0;
    let mut previous = 0; // the value just to the right
    for c in s.chars().rev() {
        match roman_value(c) {
            Some(value) => {
                if value < previous {
                    total -= value;
                } else {
                    total += value;
                }
                previous = value;
            }
            None => ok = false, // one bad character spoils the whole numeral
        }
    }
    if ok {
        Some(total)
    } else {
        None
    }
}
'''
set_args(F2, "6.2", "Roman numerals", solution=sol,
         bad=[("if value < previous", "if value <= previous"), ("let mut ok = !s.is_empty();", "let mut ok = true;")],
         hints=["Walk the numeral from right to left with s.chars().rev(), remembering the previous value.",
                "A value smaller than the one to its right is subtracted (the I in IV), otherwise it is added.",
                "Keep a bool that turns false when roman_value(c) is None (or the string is empty), and return None at the end if it did."],
         explain="Reading from the right makes the subtract rule a single comparison with the previous value. Remembering that a character was invalid and answering None at the end means a half-converted total never escapes.")

# 2.2c: no `as` casts before lesson 3.2
F1 = "rs_practice1.py"
for name in ("prompt", "solution"):
    v = cur(F1, "2.2", "Dice without a crate", name)
    v = v.replace(" Return it as a u8.", " Return it as a u64.").replace("fn roll(seed: u64) -> u8 {\n    ((next_seed(seed) >> 33) % 6 + 1) as u8", "fn roll(seed: u64) -> u64 {\n    (next_seed(seed) >> 33) % 6 + 1")
    set_args(F1, "2.2", "Dice without a crate", **{name: v})
st = cur(F1, "2.2", "Dice without a crate", "starter").replace("fn roll(seed: u64) -> u8 {", "fn roll(seed: u64) -> u64 {")
set_args(F1, "2.2", "Dice without a crate", starter=st,
         hints=["Use seed.wrapping_mul(...) and .wrapping_add(...): plain * would panic on overflow in a debug build.", "roll calls next_seed, then shifts with >> 33.", "Then % 6 gives 0 to 5, and + 1 turns that into 1 to 6."])
