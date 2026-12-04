"""Dependency order on the Rust page: examples, open exercises, prompts and lesson text use only what
the current lesson or an earlier one has introduced.   usage: python3 page_rs.py page.html (idempotent)"""
import sys, os, re
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from page_lib import Page
P = Page(sys.argv[1])
c = P.c

# ------------------------------------------------------------------ lesson text: short, explicit introductions
P.prose_add("1.2", "how", "`let name = \"Ferris\";` gives a value a name, so `println!(\"Hello, {name}!\")` can print it. Chapter 2 and lesson 3.1 cover variables properly.")
P.prose_add("2.3", "how", "The practice for this lesson uses one more tool, covered fully in lesson 3.5: `if guess > 100 { ... }` runs the block only when the condition is true, and `||` means \"or\", so `if guess < 1 || guess > 100 { continue; }` skips numbers outside the game.")
P.prose_add("4.1", "how", "A few methods you will meet in this chapter's examples, all covered again in chapter 8: `s.push_str(\", world\")` and `s.push('!')` add to the end of a String, `s.to_uppercase()` returns a new upper-case String, `s.len()` counts bytes, `text.split_whitespace()` hands out the words one at a time for a `for` loop, `text.chars()` hands out the characters, and adding `.count()` (`text.chars().count()`) counts what was handed out.")
P.prose_add("4.1", "how", "A `Vec` is a growable list that owns its items on the heap, the way a String owns its text: `let mut scores = vec![10, 20, 30];` makes one, `scores.push(40);` adds to the end, and `scores[0]` reads the first item. Chapter 8 covers vectors in full; here they show ownership with more than one value.")
P.prose_add("5.1", "how", "To print a whole struct with `{:?}`, put `#[derive(Debug)]` on the line above `struct`. `derive` asks the compiler to write standard abilities for you: `Debug` for `{:?}`, `Clone` for `.clone()`, `PartialEq` for `==`, as in `#[derive(Debug, Clone, PartialEq)]`. Lesson 5.2 shows Debug at work, and chapter 10 explains these abilities, called traits.")
P.prose_add("6.1", "how", "The standard library has a second enum built the same way: `Result<T, E>`, with the variants `Ok(T)` for success and `Err(E)` for failure. `parse` already returned one in chapter 2. Your own functions can return one too, such as `fn parse_age(text: &str) -> Result<u32, String>`, and the caller matches on `Ok(age)` and `Err(message)`. Chapter 9 covers error handling with Result in depth.")
P.prose_add("8.1", "how", "`.collect()` gathers the items an iterator hands out into a collection: `let letters: Vec<char> = \"abc\".chars().collect();` makes a Vec, and collecting chars into a `String` builds text. The type you ask for decides what gets built. `v.sort()` puts a vector in ascending order and `v.reverse()` flips it.")

# ------------------------------------------------------------------ distractors that named a much later feature
for lid, title, old, new in [
    ("3.1", "Assigning twice to an immutable variable", "Wrap the second assignment in `unsafe`.", "Add a semicolon after the first assignment."),
    ("5.3", "Calling a &mut self method on an immutable binding", "Wrap the call in `unsafe`.", "Rename the method so it starts with `set_`."),
    ("9.2", "? needs a function that returns Result", "Wrapping the whole body in `unsafe`.", "Putting the `?` on its own line."),
    ("16.2", "A sent value belongs to the channel", "Wrap the send in `unsafe`.", "Send it twice so one copy stays."),
    ("18.3", "Encoding states as types makes invalid calls impossible", "`content` requires `unsafe`.", "`content` is only allowed inside `main`."),
]:
    ch = P.ex_by_title(lid, title)["check"]
    ch["options"] = [new if o == old else o for o in ch["options"]]

# ------------------------------------------------------------------ chapter 1
x = P.ex_by_title("1.1", "Asking the compiler about itself")
if x:
    c["deep"]["1.1"]["examples"].remove(x)
    x["code"] = """fn main() {
    println!("Target OS: {}, architecture: {}", std::env::consts::OS, std::env::consts::ARCH);
    println!("A usize here is {} bytes", std::mem::size_of::<usize>());
    println!("Built with debug checks: {}", cfg!(debug_assertions));
}"""
    x["output"] = "Target OS: linux, architecture: x86_64\nA usize here is 8 bytes\nBuilt with debug checks: true"
    x["note"] = "`std::env::consts` and `std::mem::size_of` report which platform the program was built for. A `usize`, the type used for sizes and indexes, is 8 bytes on 64-bit systems. `cfg!(debug_assertions)` is true in a normal build; compiling with `rustc -O main.rs` (or `cargo build --release`) turns the debug checks off, so the last line would say false."
    x["check"] = {"kind": "predict", "q": "The same file is compiled with `rustc -O main.rs`, which turns on optimisation and turns off debug checks. What does the last line print?",
                  "options": ["`Built with debug checks: false`", "`Built with debug checks: true`", "`Built with debug checks: -O`", "Nothing: `cfg!` only works in Cargo projects."],
                  "answer": 0, "explain": "`cfg!(debug_assertions)` is decided when the program is compiled. `-O` (like `cargo build --release`) turns debug assertions off, so it becomes false."}
    c["deep"]["1.2"]["examples"].append(x)

x = P.ex_by_title("1.3", "Reading arguments passed with cargo run --")
if x:
    x.update({"title": "Your Cargo.toml, read at compile time",
              "code": """fn main() {
    println!("package: {}", env!("CARGO_PKG_NAME"));
    println!("version: {}", env!("CARGO_PKG_VERSION"));
    println!("built from: {}", file!());
}""",
              "output": "package: hello_cargo\nversion: 0.1.0\nbuilt from: src/main.rs",
              "note": "Cargo hands the `[package]` name and version from Cargo.toml to the compiler, and `env!` writes them into the program. `file!()` is the source file being compiled. Change `version` in Cargo.toml and `cargo run` again: Cargo notices the change, rebuilds, and the program prints the new number.",
              "check": {"kind": "predict", "q": "You change `version = \"0.1.0\"` to `version = \"0.2.0\"` in Cargo.toml and type `cargo run` again. What does the second line print?",
                        "options": ["`version: 0.2.0`", "`version: 0.1.0`", "An error: you must run `cargo build` by hand first.", "`version: 0.1.0 -> 0.2.0`"],
                        "answer": 0, "explain": "`cargo run` checks whether anything changed since the last build. Cargo.toml changed, so it rebuilds, and `env!(\"CARGO_PKG_VERSION\")` picks up 0.2.0."}})

# ------------------------------------------------------------------ chapter 2
x = P.ex_by_title("2.2", "A secret number from the rand crate")
x["code"] = """fn main() {
    let secret = rand::random_range(1..=100);
    println!("secret is between 1 and 100: {}", (1..=100).contains(&secret));

    let roll = rand::random_range(1..=6);
    println!("a die roll is between 1 and 6: {}", (1..=6).contains(&roll));

    let fraction: f64 = rand::random();
    println!("a random f64 is at least 0 and below 1: {}", (0.0..1.0).contains(&fraction));
}"""
x["output"] = "secret is between 1 and 100: true\na die roll is between 1 and 6: true\na random f64 is at least 0 and below 1: true"
x["note"] = "The numbers differ on every run, so the example prints facts that are always true: each value is inside its range. `1..=6` includes 6, while `0.0..1.0` stops just below 1. `rand::random()` produces whatever type you ask for, here an `f64`. The crate was declared in Cargo.toml as `rand = \"0.9\"`."

x = P.ex_by_title("2.3", "The finished game, with scripted guesses")
x["code"] = """use std::cmp::Ordering;
use std::io;

fn main() {
    let secret: u32 = 42; // the real game uses rand::random_range(1..=100)
    let mut tries = 0;
    loop {
        let mut line = String::new();
        io::stdin().read_line(&mut line).expect("Failed to read line");
        let guess: u32 = match line.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("{:?} is not a number, try again", line.trim());
                continue;
            }
        };
        tries += 1;
        match guess.cmp(&secret) {
            Ordering::Less => println!("{guess}: too small!"),
            Ordering::Greater => println!("{guess}: too big!"),
            Ordering::Equal => {
                println!("{guess}: you win after {tries} tries!");
                break;
            }
        }
    }
}"""
P.sub(x, "note", "Each line of input is parsed;", "Each pass of the loop reads one line and parses it;")

e = P.exercise("2.3b")
e["solution"] = """use std::cmp::Ordering;
use std::io;

fn main() {
    let secret: u32 = rand::random_range(1..=100);
    let mut turn = 0;
    loop {
        turn += 1;
        if turn > 7 {
            println!("Out of guesses. The number was {secret}.");
            break;
        }
        println!("Guess {turn} of 7:");
        let mut line = String::new();
        io::stdin().read_line(&mut line).expect("Failed to read line");
        let guess: u32 = match line.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Type a number from 1 to 100. That turn is lost.");
                continue;
            }
        };
        if guess < 1 || guess > 100 {
            println!("Type a number from 1 to 100. That turn is lost.");
            continue;
        }
        match guess.cmp(&secret) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You win!");
                break;
            }
        }
    }
}"""
e["hints"] = ["Count turns in a mut variable that starts at 0 and goes up by one at the top of the loop.",
              "When the count passes 7, print the secret and break out of the loop.",
              "Use if guess < 1 || guess > 100 to reject out-of-range numbers, then continue to the next turn."]

# ------------------------------------------------------------------ chapter 3
x = P.ex_by_title("3.1", "mut, const and shadowing side by side")
P.sub(x, "code", """    let mut total = 0;
    for hours in [1, 2, 3] {
        total += hours * SECONDS_PER_HOUR;
    }""", """    let mut total = SECONDS_PER_HOUR; // one hour
    total += 2 * SECONDS_PER_HOUR;     // two more
    total += 3 * SECONDS_PER_HOUR;     // and three more""")

e = P.exercise("3.2b")
e["solution"] = """fn main() {
    let a: u8 = 200;
    let b: u8 = 100;
    println!("saturating: {}", a.saturating_add(b)); // stops at 255
    println!("wrapping: {}", a.wrapping_add(b)); // starts again after 255: 44
    println!("when it fits: {}", a.saturating_add(50)); // 250, nothing to clamp
}"""
e["hints"] = ["Give both numbers the type u8: let a: u8 = 200;", "a.saturating_add(b) stops at the largest u8, 255.", "a.wrapping_add(b) starts again from 0 after 255, so 300 becomes 44."]
e["explain"] = "A plain a + b would panic in a debug build, because 300 doesn't fit in a u8. Naming the behaviour you want turns overflow into a decision instead of a crash. checked_add, which reports overflow as a missing value, comes back in chapter 6 with Option."
r = P.row("3.2b"); r["t"] = "Overflow on purpose"
r["p"] = "In main, add the u8 values 200 and 100 with saturating_add and with wrapping_add, and print both results. Then add 200 and 50 with saturating_add and print that too."

x = P.eg("3.3")
P.sub(x, "code", """

    let i = 10;
    match months.get(i) {               // get returns None instead of panicking
        Some(m) => println!("{m}"),
        None => println!("no month at index {i}"),
    }""", "")
P.sub(x, "output", "\nno month at index 10", "")

x = P.ex_by_title("3.3", "Tuples, arrays and safe indexing") or P.ex_by_title("3.3", "Tuples and arrays together")
x["title"] = "Tuples and arrays together"
x["code"] = """fn main() {
    let reading = ("Montréal", -7.5, 'C');
    let (city, temp, unit) = reading;
    println!("{city}: {temp}°{unit} (also {} via .1)", reading.1);

    let temps = [-7, -3, 2, -1, 4];
    let mut lo = temps[0];
    let mut hi = temps[0];
    for t in temps {
        lo = lo.min(t);
        hi = hi.max(t);
    }
    println!("lowest {lo}, highest {hi}, {} readings", temps.len());

    let grid = [[0u8; 3]; 2];
    println!("grid: {grid:?}");
    for (day, t) in temps.iter().enumerate() {
        if *t > 0 {
            println!("day {day} was above zero");
        }
    }
}"""
x["output"] = "Montréal: -7.5°C (also -7.5 via .1)\nlowest -7, highest 4, 5 readings\ngrid: [[0, 0, 0], [0, 0, 0]]\nday 2 was above zero\nday 4 was above zero"
x["note"] = "The tuple mixes a string, a float and a char, read both by destructuring and with `.1`. The loop keeps the lowest and highest reading so far, starting from the first reading rather than 0. `[[0u8; 3]; 2]` builds a 2×3 grid, and `enumerate` hands out each position with its value; `*t` reads the number the reference points to."
x["check"] = {"kind": "predict", "q": "The readings array holds 3, -3, 4, -7 and 0. What does the lowest/highest line print?",
              "options": ["`lowest -7, highest 4, 5 readings`", "`lowest 3, highest 0, 5 readings`", "`lowest -3, highest 4, 5 readings`", "`lowest 0, highest 4, 5 readings`"],
              "answer": 0, "explain": "Both start at the first reading, 3. The loop lowers `lo` to -3 and then -7, and raises `hi` to 4. Starting at 0 instead would be wrong for all-negative readings."}

e = P.exercise("3.3a")
e["solution"] = """fn main() {
    let pair = (7, String::from("seven"));
    let (n, s) = pair; // destructure: n is 7, s owns the text
    let swapped = (s, n);
    println!("{:?}", swapped);
}"""
e["hints"] = ["Destructure the tuple with let (n, s) = pair;", "Build a new tuple with the values the other way round: (s, n).", "{:?} prints a tuple with its parentheses: (\"seven\", 7)."]
e["explain"] = "Destructuring moves the String out of pair into s, and then into swapped; the number is simply copied. Lesson 3.4 turns steps like these into a function that takes a tuple and returns one."
r = P.row("3.3a"); r["t"] = "Swap a pair"
r["p"] = "Make the tuple (7, String::from(\"seven\")), destructure it into two variables, and build a new tuple with the two values in the opposite order. Print it with {:?}."

x = P.ex_by_title("3.4", "Expressions everywhere")
P.sub(x, "code", '    println!("{:?}", [95, 80, 51, 12, 140].map(grade));', '    let letters = [grade(95), grade(80), grade(51), grade(12), grade(140)];\n    println!("{letters:?}");')
P.sub(x, "note", " `.map(grade)` applies the function to every array element.", " The array of letters is built by calling `grade` once for each score.")

for eid in ("3.4a", "3.5b", "4.3a", "4.4b", "5.2a", "5.3a", "6.1a", "6.2b", "6.3b", "7.2b", "8.1b", "8.2a", "9.2a", "9.3a",
            "10.1a", "10.1b", "10.2b", "10.3b"):
    P.strip_tests(eid)

x = P.ex_by_title("3.5", "loop with a value, labels, ranges")
P.sub(x, "code", """    let countdown: Vec<u32> = (1..=10).rev().step_by(3).collect();
    println!("countdown: {countdown:?}");""", """    print!("countdown:");
    for n in (1..=10).rev().step_by(3) {
        print!(" {n}"); // print! is println! without the newline
    }
    println!();""")
P.sub(x, "output", "countdown: [10, 7, 4, 1]", "countdown: 10 7 4 1")
x["check"]["options"] = ["`countdown: 10 7 4`", "`countdown: 1 4 7 10`", "`countdown: 9 6 3`", "`countdown: 10 7 4 1`"]

# ------------------------------------------------------------------ chapter 4
x = P.ex_by_title("4.1", "Moves, clones, copies and drops") or P.ex_by_title("4.1", "Moves, clones, copies and scopes")
x["title"] = "Moves, clones, copies and scopes"
x["code"] = """fn main() {
    let s1 = String::from("hello");
    let s2 = s1;                                  // move: s1 is no longer valid
    let s3 = s2.clone();                          // deep copy of the heap text
    println!("s2 = {s2}, s3 = {s3}, same heap data? {}", s2.as_ptr() == s3.as_ptr());

    let x = 5;
    let y = x;                                    // i32 is Copy: both stay usable
    println!("x = {x}, y = {y}");

    {
        let inner = String::from("inner value");
        println!("inside the block: {inner}");
    }                                             // inner is dropped here: its heap text is freed
    println!("after the block");
}"""
x["output"] = "s2 = hello, s3 = hello, same heap data? false\nx = 5, y = 5\ninside the block: inner value\nafter the block"
x["note"] = "After the move, only `s2` owns the text; the clone has its own heap buffer, which is why the pointers differ. Integers are simply copied. `inner` is dropped at the closing brace of its block: Rust frees its heap memory right there, and using `inner` after the block would not compile."
x["check"] = {"kind": "pick", "q": "Which line, added straight after `let s2 = s1;`, would stop the program from compiling?",
              "options": ["`println!(\"{s1}\");`", "`println!(\"{s2}\");`", "`let s4 = s2.clone();`", "`println!(\"{x}\");`"],
              "answer": 0, "explain": "`let s2 = s1;` moved the String into `s2`, so `s1` can no longer be used. `s2` still owns it, cloning `s2` is fine, and `x` is an integer that was only copied."}

e = P.exercise("4.1b")
e["solution"] = """fn main() {
    let a = String::from("a");
    {
        let b = String::from("b");
        println!("inside: {a} and {b}");
    } // b is dropped here
    let c = String::from("c");
    println!("after: {a} and {c}");
    // println!("{b}"); // error[E0425]: cannot find value `b` in this scope
} // c is dropped first, then a: the reverse of the order they were created"""
e["hints"] = ["Create a outside any block, then open a block { } and create b inside it.", "Print b inside the block; after the closing brace, try to print it and read the error.", "Values are dropped at the end of the scope that owns them; within one scope, in reverse order of creation."]
e["explain"] = "Every value has one owner, and the owner's scope decides when the value is freed. Reverse order matters because a later value may still refer to an earlier one. Lesson 15.2 shows how to run your own code at the moment a value is dropped."
r = P.row("4.1b"); r["t"] = "Scopes and drops"
r["p"] = "Create three Strings: one at the top of main, one inside a nested block, one after the block. Print them, mark with a comment where each one is dropped, then try to use the inner String after its block and read the compiler's error."

x = P.ex_by_title("4.3", "Shared and mutable borrows in practice")
P.sub(x, "code", """fn longest_word(text: &str) -> usize {
    text.split_whitespace().map(|w| w.len()).max().unwrap_or(0)
}""", """fn longest_word(text: &str) -> usize {
    let mut longest = 0;
    for word in text.split_whitespace() {
        if word.len() > longest {
            longest = word.len();
        }
    }
    longest
}""")

FIRST_WORD = """fn first_word(s: &str) -> &str {
    let bytes = s.as_bytes();
    for (i, &byte) in bytes.iter().enumerate() {
        if byte == b' ' {
            return &s[..i];
        }
    }
    &s[..]
}"""
x = P.ex_by_title("4.4", "first_word and friends with slices")
P.sub(x, "code", """fn first_word(s: &str) -> &str {
    s.split_whitespace().next().unwrap_or("")
}""", FIRST_WORD)
P.sub(x, "code", """fn sum(values: &[i32]) -> i32 {
    values.iter().sum()
}""", """fn sum(values: &[i32]) -> i32 {
    let mut total = 0;
    for v in values {
        total += v;
    }
    total
}""")
P.sub(x, "code", '    println!("{} bytes, {} chars, last char {:?}", word.len(), word.chars().count(), word.chars().last());',
      '    println!("{} bytes, {} chars", word.len(), word.chars().count());')
P.sub(x, "output", "5 bytes, 4 chars, last char Some('é')", "5 bytes, 4 chars")
x["check"] = {"kind": "predict", "q": "For the text \"café\", what does the byte-and-char line print?",
              "options": ["`4 bytes, 4 chars`", "`5 bytes, 5 chars`", "`4 bytes, 5 chars`", "`5 bytes, 4 chars`"], "answer": 3,
              "explain": "Strings are UTF-8: \"é\" takes two bytes, so \"café\" has 5 bytes but 4 characters. `len()` counts bytes and `chars().count()` counts characters."}
P.sub(x, "note", "Because `first_word` takes `&str`,", "`first_word` is the book's version: it walks the bytes and returns the slice up to the first space. Because it takes `&str`,")

x = P.ex_by_title("4.4", "A slice keeps its source borrowed")
P.sub(x, "code", """fn first_word(s: &str) -> &str {
    s.split_whitespace().next().unwrap_or("")
}""", FIRST_WORD)
x["output"] = re.sub(r"--> main\.rs:(\d+):", lambda m: f"--> main.rs:{int(m.group(1)) + 6}:", x["output"]) if "main.rs:8:5" in x["output"] else x["output"]
x["output"] = x["output"].replace("\n7 |     let word", "\n13 |     let word").replace("\n8 |     text.clear", "\n14 |     text.clear").replace("\n9 |     println!", "\n15 |     println!")

e = P.strip_tests("4.4a")
e["solution"] = """fn last_word(s: &str) -> &str {
    let mut start = 0;
    for (i, &byte) in s.as_bytes().iter().enumerate() {
        if byte == b' ' {
            start = i + 1; // the word after this space starts here
        }
    }
    &s[start..]
}

fn main() {
    println!("{}", last_word("the quick brown fox"));
    println!("{}", last_word("rust"));
}"""
e["hints"] = ["Walk the bytes like first_word: for (i, &byte) in s.as_bytes().iter().enumerate().", "Each time you see a space (b' '), remember i + 1: the next word starts there.", "After the loop, &s[start..] is the last word; with no space at all, start is still 0 and you get the whole string."]
r = P.row("4.4a"); r["p"] = r["p"].replace("Test it with", "Print it for")

P.save()
print("page part 1 done")

# 4.4: compiler output for the longer first_word, as rustc prints it
P3 = Page(sys.argv[1])
x = P3.ex_by_title("4.4", "A slice keeps its source borrowed")
x["output"] = """error[E0502]: cannot borrow `text` as mutable because it is also borrowed as immutable
  --> main.rs:14:5
   |
13 |     let word = first_word(&text);
   |                           ----- immutable borrow occurs here
14 |     text.clear();
   |     ^^^^^^^^^^^^ mutable borrow occurs here
15 |     println!("the first word was {word}");
   |                                   ---- immutable borrow later used here"""
P3.save()
