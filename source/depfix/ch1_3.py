"""Dependency order, chapters 1-3: practice uses only what its lesson (or an earlier one) taught."""
import sys, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from specedit import edit_block, replace_block

SIG = ("// Written for you: the first line names the function, its inputs with their types,\n"
       "// and the type it gives back after ->. Lesson 3.4 shows how to write these yourself.\n"
       "// Replace todo!() with your code; a last line without a semicolon is the value given back.\n")
F1 = "rs_practice1.py"

# 1.1: signature explained, format! explained
edit_block(F1, "1.1", "A version banner", [
    ("r'''pub fn version_banner(major: u32, minor: u32, patch: u32) -> String {\n    todo!()",
     "r'''" + SIG + "fn version_banner(major: u32, minor: u32, patch: u32) -> String {\n    todo!()"),
    ("r'''pub fn version_banner(major: u32, minor: u32, patch: u32) -> String {\n    format!",
     "r'''fn version_banner(major: u32, minor: u32, patch: u32) -> String {\n    format!"),
    ('["format! works like println! but returns a String instead of printing."',
     '["format! takes the same text and {} placeholders as println! (lesson 1.2), but gives the text back as a String instead of printing it."'),
])

# 1.2: chapter 1 only has println!/format!; no trim, no if
replace_block(F1, "1.2", "Hello, anyone", r'''ex("1.2", "Hello, anyone",
   "Write greeting(name) that returns a greeting for name.\n\n"
   "Specification:\n- name is text (a &str).\n- Return a String in the form Hello, NAME!\n\n"
   "Examples:\n- greeting(\"Ada\") returns \"Hello, Ada!\"\n- greeting(\"Grace Hopper\") returns \"Hello, Grace Hopper!\"\n\n"
   "Edge cases: the name is used exactly as given, spaces included.",
   r\'\'\'''' + SIG + r'''fn greeting(name: &str) -> String {
    todo!()
}
\'\'\',
   r\'\'\'fn greeting(name: &str) -> String {
    format!("Hello, {name}!")
}
\'\'\',
   [("A name", 'assert_eq!(greeting("Ada"), "Hello, Ada!", "greeting(\\"Ada\\")");'),
    ("Another name", 'assert_eq!(greeting("Ferris"), "Hello, Ferris!", "greeting(\\"Ferris\\")");'),
    ("Two words", 'assert_eq!(greeting("Grace Hopper"), "Hello, Grace Hopper!", "greeting(\\"Grace Hopper\\")");')],
   [('"Hello, {name}!"', '"Hello {name}!"'), ('"Hello, {name}!"', '"Hello, {name}"')],
   ["format! works like println!, but gives the text back instead of printing it.", "A name can go straight inside the braces: {name}.", "The comma after Hello and the ! at the end are part of the text the tests expect."],
   "format! builds the text with the same placeholders as println!. Because it is the last line and has no semicolon, its String becomes the function's result.")''')

# 1.3: a profile name instead of a bool, so no if is needed yet
replace_block(F1, "1.3", "Where Cargo puts your program", r'''ex("1.3", "Where Cargo puts your program",
   "Write binary_path(name, profile) that returns the path where cargo build puts a program, using forward slashes.\n\n"
   "Specification:\n- cargo build puts a program in target/debug/NAME; cargo build --release puts it in target/release/NAME.\n- profile is the folder name, \"debug\" or \"release\".\n\n"
   "Examples:\n- binary_path(\"hello\", \"debug\") returns \"target/debug/hello\"\n- binary_path(\"hello\", \"release\") returns \"target/release/hello\"",
   r\'\'\'''' + SIG + r'''fn binary_path(name: &str, profile: &str) -> String {
    todo!()
}
\'\'\',
   r\'\'\'fn binary_path(name: &str, profile: &str) -> String {
    format!("target/{profile}/{name}")
}
\'\'\',
   [("Debug build", 'assert_eq!(binary_path("hello", "debug"), "target/debug/hello", "binary_path(\\"hello\\", \\"debug\\")");'),
    ("Release build", 'assert_eq!(binary_path("hello", "release"), "target/release/hello", "binary_path(\\"hello\\", \\"release\\")");'),
    ("Another name", 'assert_eq!(binary_path("guessing_game", "release"), "target/release/guessing_game", "binary_path(\\"guessing_game\\", \\"release\\")");')],
   [('"target/{profile}/{name}"', '"target/{name}/{profile}"'), ('"target/{profile}/{name}"', '"target/{name}"')],
   ["The path always starts with target/.", "Then comes the profile folder, then the program's name: target/PROFILE/NAME.", "Build it with format!(\"target/{profile}/{name}\")."],
   "The debug and release folders sit side by side under target/, which is why a release build doesn't replace the program you were debugging.")''')

# 2.1: what lesson 2.1 teaches: trim, parse with a type, expect
replace_block(F1, "2.1", "Parse a guess", r'''ex("2.1", "Parse a guess",
   "Write parse_guess(input) that turns a line typed by the player into a number, the way the guessing game does.\n\n"
   "Specification:\n- Ignore the spaces and the newline around the input.\n- Return the number as a u32.\n- If the line is not a number, stop the program with expect and the message \"Please type a number!\".\n\n"
   "Examples:\n- parse_guess(\"42\\n\") returns 42\n- parse_guess(\"  7 \") returns 7\n- parse_guess(\"abc\") stops with \"Please type a number!\"\n\n"
   "Edge cases: 0 is a number too, so parse_guess(\"0\") returns 0.",
   r\'\'\'''' + SIG + r'''fn parse_guess(input: &str) -> u32 {
    todo!()
}
\'\'\',
   r\'\'\'fn parse_guess(input: &str) -> u32 {
    input.trim().parse().expect("Please type a number!")
}
\'\'\',
   [("A guess with a newline", 'assert_eq!(parse_guess("42\\n"), 42, "parse_guess(\\"42\\\\n\\")");'),
    ("Spaces around it", 'assert_eq!(parse_guess("  7 "), 7, "parse_guess(\\"  7 \\")");\nassert_eq!(parse_guess("0"), 0, "parse_guess(\\"0\\")");'),
    ("Not a number stops the program", 'parse_guess("abc");', '#[should_panic(expected = "Please type a number!")]')],
   [("input.trim().parse()", "input.parse()"), ('expect("Please type a number!")', 'expect("Not a number")')],
   ["input.trim() gives the text without the spaces and newline around it.", "parse() turns text into a number. The return type u32 tells it which kind of number to make.", "parse can fail, so it gives back a Result; .expect(\"Please type a number!\") takes the number out, or stops the program with that message."],
   "This is exactly the line from the guessing game: trim, then parse, then expect. Without trim, the newline that read_line keeps would make every guess fail to parse. Lesson 2.3 replaces expect with a match, so a bad line asks again instead of stopping.")''')

# 2.2: signature comment only
edit_block(F1, "2.2", "Dice without a crate", [
    ("r'''pub fn next_seed(seed: u64) -> u64 {\n    todo!()", "r'''" + SIG + "fn next_seed(seed: u64) -> u64 {\n    todo!()"),
])

# 2.3: the lesson is cmp + match; the counting half needed for loops, if and Option
replace_block(F1, "2.3", "Too small, too big", r'''ex("2.3", "Too small, too big",
   "Write feedback(secret, guess) that returns what the guessing game says about one guess.\n\n"
   "Specification:\n- Return \"Too small!\", \"Too big!\" or \"You win!\" as a String.\n- Compare with cmp and match on std::cmp::Ordering.\n\n"
   "Examples:\n- feedback(50, 20) returns \"Too small!\"\n- feedback(50, 80) returns \"Too big!\"\n- feedback(50, 50) returns \"You win!\"\n\n"
   "Edge cases: the numbers right next to the secret, 49 and 51, are too small and too big.",
   r\'\'\'use std::cmp::Ordering;

''' + SIG + r'''fn feedback(secret: u32, guess: u32) -> String {
    todo!()
}
\'\'\',
   r\'\'\'use std::cmp::Ordering;

fn feedback(secret: u32, guess: u32) -> String {
    match guess.cmp(&secret) {
        Ordering::Less => String::from("Too small!"),
        Ordering::Greater => String::from("Too big!"),
        Ordering::Equal => String::from("You win!"),
    }
}
\'\'\',
   [("Too small", 'assert_eq!(feedback(50, 20), "Too small!", "feedback(50, 20)");\nassert_eq!(feedback(50, 49), "Too small!", "feedback(50, 49)");'),
    ("Too big", 'assert_eq!(feedback(50, 80), "Too big!", "feedback(50, 80)");\nassert_eq!(feedback(50, 51), "Too big!", "feedback(50, 51)");'),
    ("A win", 'assert_eq!(feedback(50, 50), "You win!", "feedback(50, 50)");\nassert_eq!(feedback(1, 1), "You win!", "feedback(1, 1)");')],
   [('Ordering::Less => String::from("Too small!"),\n        Ordering::Greater => String::from("Too big!")', 'Ordering::Less => String::from("Too big!"),\n        Ordering::Greater => String::from("Too small!")'), ("guess.cmp(&secret)", "secret.cmp(&guess)")],
   ["guess.cmp(&secret) gives Ordering::Less, Ordering::Greater or Ordering::Equal.", "match on it with one arm for each of the three.", "Each arm gives back its message: Ordering::Less => String::from(\"Too small!\"),"],
   "match on Ordering makes you handle all three outcomes, so no case is forgotten. Comparing guess with secret (not the other way round) decides whether Less means too small, which is the classic swapped-message bug.")''')

# 3.1: shadowing without iterator methods
edit_block(F1, "3.1", "Constants and shadowing", [
    ("inner_spaces(text) using shadowing", "trimmed_len(text) using shadowing"),
    ("- inner_spaces counts the spaces between the words: first shadow text with its trimmed version (let text = text.trim();), then count the ' ' characters.",
     "- trimmed_len returns how many bytes are left after removing the spaces around text: first shadow text with its trimmed version (let text = text.trim();), then return text.len()."),
    ('- inner_spaces(\\"  a b  c \\") returns 3', '- trimmed_len(\\"  a b  c \\") returns 6'),
    ("text without spaces between words gives 0.", "text that is only spaces gives 0."),
    ("r'''pub const SECONDS_PER_MINUTE: u32 = 0; // set the right values\npub const SECONDS_PER_HOUR: u32 = 0;\n\npub fn",
     "r'''" + SIG + "const SECONDS_PER_MINUTE: u32 = 0; // set the right values\nconst SECONDS_PER_HOUR: u32 = 0;\n\nfn"),
    ("pub fn inner_spaces(text: &str) -> usize {\n    todo!()", "fn trimmed_len(text: &str) -> usize {\n    todo!()"),
    ("r'''pub const SECONDS_PER_MINUTE: u32 = 60;\npub const SECONDS_PER_HOUR: u32 = 3600;\n\npub fn", "r'''const SECONDS_PER_MINUTE: u32 = 60;\nconst SECONDS_PER_HOUR: u32 = 3600;\n\nfn"),
    ("pub fn inner_spaces(text: &str) -> usize {\n    let text = text.trim();\n    text.matches(' ').count()", "fn trimmed_len(text: &str) -> usize {\n    let text = text.trim();\n    text.len()"),
    ('("Spaces between words", \'assert_eq!(inner_spaces("  a b  c "), 3, "inner_spaces(\\\\"  a b  c \\\\")");\\nassert_eq!(inner_spaces(" abc "), 0, "inner_spaces(\\\\" abc \\\\")");\')',
     '("Spaces around the text", \'assert_eq!(trimmed_len("  a b  c "), 6, "trimmed_len(\\\\"  a b  c \\\\")");\\nassert_eq!(trimmed_len(" abc "), 3, "trimmed_len(\\\\" abc \\\\")");\\nassert_eq!(trimmed_len("   "), 0, "trimmed_len(\\\\"   \\\\")");\')'),
    ("\"text.matches(' ') finds every space and .count() says how many there are.\"", "\"After shadowing, text.len() counts the bytes of the trimmed text.\""),
])

# 3.2 warm-up and practice
edit_block(F1, "3.2", "Seconds to minutes and seconds", [
    ("r'''pub fn min_sec(total: u32) -> String {\n    todo!()", "r'''" + SIG + "fn min_sec(total: u32) -> String {\n    todo!()"),
])
edit_block(F1, "3.2", "Integers that don't overflow", [
    ("percent_of returns part as a percentage of whole as an f64, or None when whole is 0. Use checked arithmetic or an explicit check, never a panic.",
     "percent_of returns part as a percentage of whole as an f64, or 0.0 when whole is 0. Check for 0 first: never divide by it."),
    ("- percent_of(1, 4) returns Some(25.0)\\n- percent_of(3, 0) returns None", "- percent_of(1, 4) returns 25.0\\n- percent_of(3, 0) returns 0.0"),
    ("r'''pub fn average_u8(a: u8, b: u8) -> u8 {\n    todo!()\n}\n\npub fn percent_of(part: u32, whole: u32) -> Option<f64> {",
     "r'''" + SIG + "fn average_u8(a: u8, b: u8) -> u8 {\n    todo!()\n}\n\nfn percent_of(part: u32, whole: u32) -> f64 {"),
    ("pub fn percent_of(part: u32, whole: u32) -> Option<f64> {\n    if whole == 0 {\n        None\n    } else {\n        Some(f64::from(part) * 100.0 / f64::from(whole))\n    }",
     "fn percent_of(part: u32, whole: u32) -> f64 {\n    if whole == 0 {\n        0.0\n    } else {\n        f64::from(part) * 100.0 / f64::from(whole)\n    }"),
    ('assert_eq!(percent_of(1, 4), Some(25.0), "percent_of(1, 4)");\\nassert_eq!(percent_of(5, 5), Some(100.0), "percent_of(5, 5)");',
     'assert_eq!(percent_of(1, 4), 25.0, "percent_of(1, 4)");\\nassert_eq!(percent_of(5, 5), 100.0, "percent_of(5, 5)");'),
    ('assert_eq!(percent_of(3, 0), None, "percent_of(3, 0)");', 'assert_eq!(percent_of(3, 0), 0.0, "percent_of(3, 0)");'),
    ("For percent_of, check whole == 0 first and return None. Otherwise convert before dividing: 1 / 4 in integers is 0, but f64::from(1) / f64::from(4) is 0.25. Multiply by 100.0 and wrap the answer in Some(...).",
     "For percent_of, check whole == 0 first with if whole == 0 { 0.0 } else { ... }. Otherwise convert before dividing: 1 / 4 in integers is 0, but f64::from(1) / f64::from(4) is 0.25. Multiply by 100.0."),
])
edit_block(F1, "3.3", "The largest of five", [('r"""pub fn largest(values: [i32; 5]) -> i32 {\n    todo!()', 'r"""' + SIG + 'fn largest(values: [i32; 5]) -> i32 {\n    todo!()')])
edit_block(F1, "3.3", "Smallest and largest", [("r'''pub fn min_max(values: [i32; 5]) -> (i32, i32) {\n    todo!()", "r'''" + SIG + "fn min_max(values: [i32; 5]) -> (i32, i32) {\n    todo!()")])
print("ch1-3 specs edited")
