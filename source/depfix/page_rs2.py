"""Dependency order on the Rust page, chapters 6-12 (closures and iterator adapters wait for chapter 13).
usage: python3 page_rs2.py page.html   (idempotent)"""
import sys, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from page_lib import Page
P = Page(sys.argv[1])
c = P.c

# ------------------------------------------------------------------ chapter 6
x = P.ex_by_title("6.1", "An Option is not the value inside it")
P.sub(x, "note", "for example `price.map(|p| p * 115 / 100)` or `price.unwrap_or(0) * 115 / 100`", "for example with a `match` that has a `Some(p)` arm and a `None` arm, or with `price.unwrap_or(0) * 115 / 100`")
x["check"] = {"kind": "concept", "q": "`price` is an `Option<u32>`. Which expression adds 15% when there is a price and keeps `None` otherwise?",
              "options": ["`match price { Some(p) => Some(p * 115 / 100), None => None }`", "`price * 115 / 100`", "`price.unwrap() * 115 / 100`", "`Some(price) * 115 / 100`"],
              "answer": 0, "explain": "The `match` works on the number only inside `Some` and passes `None` through unchanged. `unwrap` would panic on `None`, and an Option can't be multiplied directly."}

x = P.ex_by_title("6.2", "Binding data, guards and catch-alls")
P.sub(x, "code", "    let total: u32 = purse.iter().map(cents).sum();", "    let mut total = 0;\n    for coin in &purse {\n        total += cents(coin);\n    }")

x = P.ex_by_title("6.3", "if let, let-else and while let")
P.sub(x, "code", "use std::collections::HashMap;\n\n", "")
P.sub(x, "code", """    let mut settings = HashMap::new();
    for line in ["width = 80", "height", "depth = deep", "margin=4"] {
        match parse_setting(line) {
            Ok((k, v)) => {
                settings.insert(k, v);
            }
            Err(e) => println!("skipped {e}"),
        }
    }
    if let Some(width) = settings.get("width") {""", """    let mut width = None;
    for line in ["width = 80", "height", "depth = deep", "margin=4"] {
        match parse_setting(line) {
            Ok((key, value)) => {
                if key == "width" {
                    width = Some(value);
                }
            }
            Err(e) => println!("skipped {e}"),
        }
    }
    if let Some(width) = width {""")

# ------------------------------------------------------------------ chapter 7
x = P.ex_by_title("7.3", "use, as, super and pub use")
P.sub(x, "code", """use std::fmt::Result as FmtResult;
use std::fmt::{self, Display};
use shop::pricing;                                   // functions: import the module
use shop::Item;                                      // types: import the item (via the re-export)

struct Price(u32);

impl Display for Price {
    fn fmt(&self, f: &mut fmt::Formatter) -> FmtResult {
        write!(f, "${}.{:02}", self.0 / 100, self.0 % 100)
    }
}
""", """use std::collections::HashMap as Stock;             // as: a shorter local name
use shop::pricing;                                   // functions: import the module
use shop::Item;                                      // types: import the item (via the re-export)

fn dollars(cents: u32) -> String {
    format!("${}.{:02}", cents / 100, cents % 100)
}
""")
P.sub(x, "code", """    println!("{} costs {} with tax", item.name, Price(total));
    println!("absolute path works too: {}", crate::shop::pricing::with_tax(100));""", """    println!("{} costs {} with tax", item.name, dollars(total));
    println!("absolute path works too: {}", crate::shop::pricing::with_tax(100));

    let mut stock = Stock::new();
    stock.insert("teapot", 3);
    println!("teapots in stock: {}", stock["teapot"]);""")
P.sub(x, "output", "absolute path works too: 115", "absolute path works too: 115\nteapots in stock: 3")
P.sub(x, "note", "`as` renamed `fmt::Result` to avoid confusing it with the ordinary `Result`,", "`as` gave `HashMap` the local name `Stock`, which is how you avoid a clash when two imports share a name,")

e = P.exercise("7.3a")
e["solution"] = """use std::{
    collections::{BTreeMap, HashMap, HashSet},
    io,
};

fn main() {
    let mut h: HashMap<&str, i32> = HashMap::new();
    h.insert("a", 1);
    let mut s: HashSet<i32> = HashSet::new();
    s.insert(1);
    s.insert(2);
    s.insert(2); // already there: a set keeps one of each
    let mut b: BTreeMap<i32, &str> = BTreeMap::new();
    b.insert(2, "two");
    b.insert(1, "one"); // a BTreeMap keeps its keys sorted
    let _stdin = io::stdin();
    println!("{h:?} {} {b:?}", s.len());
}"""

# ------------------------------------------------------------------ chapter 8
x = P.ex_by_title("8.1", "Building, reading and changing a Vec")
P.sub(x, "code", "    scores.sort_unstable_by(|a, b| b.cmp(a));", "    scores.sort();\n    scores.reverse();                                // largest first")

e = P.strip_tests("8.1a")
e["solution"] = """fn median(v: &mut Vec<i32>) -> Option<f64> {
    if v.is_empty() {
        return None;
    }
    v.sort();
    let mid = v.len() / 2;
    if v.len() % 2 == 0 {
        Some((v[mid - 1] + v[mid]) as f64 / 2.0)
    } else {
        Some(v[mid] as f64)
    }
}

fn mode(v: &[i32]) -> Option<i32> {
    let mut sorted = v.to_vec(); // a sorted copy puts equal values side by side
    sorted.sort();
    let mut best_value = None;
    let mut best_count = 0;
    let mut i = 0;
    while i < sorted.len() {
        let mut j = i;
        while j < sorted.len() && sorted[j] == sorted[i] {
            j += 1;
        }
        if j - i > best_count {
            best_count = j - i;
            best_value = Some(sorted[i]);
        }
        i = j; // jump to the next run of equal values
    }
    best_value
}

fn main() {
    let mut data = vec![3, 7, 1, 7, 2];
    println!("median {:?}, mode {:?}", median(&mut data), mode(&data));
    println!("empty: {:?} {:?}", median(&mut Vec::new()), mode(&[]));
}"""
e["hints"] = ["Sort the vector with v.sort() first; the middle element (or the average of the two middle ones) is the median.",
              "For the mode, sort a copy (v.to_vec()) so equal values sit together, then measure each run of equal values and keep the longest.",
              "Return early with if v.is_empty() { return None; }"]

x = P.ex_by_title("8.2", "Building strings and counting the right units")
P.sub(x, "code", """fn initials(full_name: &str) -> String {
    full_name.split_whitespace().filter_map(|w| w.chars().next()).flat_map(|c| c.to_uppercase()).collect()
}""", """fn initials(full_name: &str) -> String {
    let mut out = String::new();
    for word in full_name.split_whitespace() {
        let first = word.chars().next().unwrap(); // split_whitespace never gives an empty word
        for upper in first.to_uppercase() {
            out.push(upper); // one character can have a longer upper-case form
        }
    }
    out
}""")

e = P.strip_tests("8.2b")
e["solution"] = """fn title_case(s: &str) -> String {
    let mut out = String::new();
    for word in s.split_whitespace() {
        if !out.is_empty() {
            out.push(' ');
        }
        let mut first = true;
        for c in word.chars() {
            if first {
                for upper in c.to_uppercase() {
                    out.push(upper);
                }
                first = false;
            } else {
                for lower in c.to_lowercase() {
                    out.push(lower);
                }
            }
        }
    }
    out
}

fn main() {
    println!("{}", title_case("hELLO wORLD from rust"));
}"""
e["hints"] = ["Split with s.split_whitespace() and handle each word, adding a space before every word except the first.",
              "Inside a word, loop over chars() with a first flag: upper-case the first character, lower-case the rest.",
              "to_uppercase() and to_lowercase() on a char can give more than one character, so push each one with a small for loop."]

x = P.eg("8.3")
P.sub(x, "code", """    let mut pairs: Vec<_> = counts.into_iter().collect();
    pairs.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    println!("{:?}", &pairs[..3]);""", """    let mut pairs: Vec<_> = counts.into_iter().collect();
    pairs.sort();                                       // tuples sort by their first item: the word
    println!("{pairs:?}");""")
P.sub(x, "output", '[("the", 3), ("cat", 1), ("end", 1)]', '[("cat", 1), ("end", 1), ("mat", 1), ("on", 1), ("sat", 1), ("the", 3)]')

x = P.ex_by_title("8.3", "Word counts with entry, sorted for stable output")
P.sub(x, "code", """    let mut by_count: Vec<(&str, u32)> = counts.into_iter().collect();
    by_count.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    println!("top three: {:?}", &by_count[..3]);""", """    println!("\\"the\\" appears {} times", counts["the"]);
    let mut by_word: Vec<(&str, u32)> = counts.into_iter().collect();
    by_word.sort();
    println!("first three words: {:?}", &by_word[..3]);""")
P.sub(x, "code", """    stock.entry(String::from("tea")).and_modify(|n| *n -= 2).or_insert(0);
    stock.entry(String::from("cake")).and_modify(|n| *n -= 2).or_insert(5);""", """    if let Some(n) = stock.get_mut("tea") {
        *n -= 2;                                     // change a value that is already there
    }
    stock.entry(String::from("cake")).or_insert(5); // add one that is missing""")
P.sub(x, "output", 'top three: [("the", 3), ("brown", 1), ("dog", 1)]', '"the" appears 3 times\nfirst three words: [("brown", 1), ("dog", 1), ("end", 1)]')
P.sub(x, "note", "`insert` on an existing key returned the old value; `and_modify` changed tea, while cake did not exist so `or_insert` added it.",
      "`insert` on an existing key returned the old value; `get_mut` gave a mutable reference to tea's count, while cake did not exist so `or_insert` added it.")
x["check"] = {"kind": "predict", "q": "Cake is not in the map yet, so `stock.entry(String::from(\"cake\")).or_insert(5)` runs on a missing key. Which line shows the final stock, printed sorted?",
              "options": ["`stock: [(\"cake\", 0), (\"tea\", 10)]`", "`stock: [(\"cake\", 5), (\"tea\", 10)]`", "`stock: [(\"tea\", 10), (\"cake\", 5)]`", "`stock: [(\"tea\", 10)]`"],
              "answer": 1, "explain": "`or_insert` adds cake with 5 because the key was missing; tea was lowered from 12 to 10 through `get_mut`. The items are sorted before printing, which is why cake comes first: HashMap iteration order is arbitrary."}

P.strip_tests("8.3a")
P.strip_tests("8.3b")

# ------------------------------------------------------------------ chapter 9
x = P.ex_by_title("9.1", "A panic unwinds and runs destructors")
if x:
    x["title"] = "A panic stops the program with a message"
    x["code"] = """fn average(values: &[u32]) -> u32 {
    if values.is_empty() {
        panic!("average() called with no values; the caller must check first");
    }
    let mut total = 0;
    for v in values {
        total += v;
    }
    total / values.len() as u32
}

fn main() {
    println!("average of [3, 4, 8] = {}", average(&[3, 4, 8]));
    let readings: Vec<u32> = Vec::new();
    println!("average of nothing = {}", average(&readings));
    println!("never printed");
}"""
    x["output"] = "average of [3, 4, 8] = 5\n\nthread 'main' panicked at main.rs:3:9:\naverage() called with no values; the caller must check first\nnote: run with `RUST_BACKTRACE=1` environment variable to display a backtrace"
    x["note"] = "The second call broke the function's precondition, so it panicked with a message explaining whose mistake it was, including the file and line. As the panic unwinds out of `main`, Rust still frees every value that is alive, so memory and open files are cleaned up; lesson 15.2 shows how to run your own cleanup code at that moment. The last line never ran."
    x["check"] = {"kind": "pick", "q": "`average(&readings)` panics because the Vec is empty. Which line is never printed?",
                  "options": ["`never printed`", "`average of [3, 4, 8] = 5`", "`average() called with no values; the caller must check first`"],
                  "answer": 0, "explain": "The panic stops `main` at the second call, after printing its message. Code after the panicking call never runs."}

x = P.ex_by_title("9.1", "Panics hiding in everyday operations, caught to inspect them")
if x:
    x["title"] = "expect puts your explanation into the panic"
    x["code"] = """fn main() {
    let port: u16 = "8080".parse().expect("port must be a number");
    println!("port {port}");
    let retries: u32 = "three".parse().expect("retries must be a number");
    println!("retries {retries}");
}"""
    x["output"] = "port 8080\n\nthread 'main' panicked at main.rs:4:40:\nretries must be a number: ParseIntError { kind: InvalidDigit }\nnote: run with `RUST_BACKTRACE=1` environment variable to display a backtrace"
    x["note"] = "Indexing past the end of a Vec, `unwrap` on `None` or `Err`, and dividing an integer by zero all panic the same way on bad data. `expect` puts your own explanation in front of the underlying error, which makes it far more useful than a bare `unwrap`: the message says what was expected, and the location says where to look."

e = P.strip_tests("9.1b")
e["solution"] = """fn percentage(part: u32, whole: u32) -> f64 {
    if whole == 0 {
        panic!("whole must not be zero");
    }
    part as f64 / whole as f64 * 100.0
}

fn main() {
    println!("{:.1}%", percentage(3, 8));
    println!("{:.1}%", percentage(1, 0)); // panics: whole must not be zero
}"""
e["hints"] = ['if whole == 0 { panic!("whole must not be zero"); } stops the program with that message.', "Convert to f64 before dividing.", "Run it: the first line prints 37.5%, then the second call panics and names the file and line."]
r = P.row("9.1b"); r["p"] = "Write fn percentage(part: u32, whole: u32) -> f64 that panics with the message \"whole must not be zero\" when whole is 0. Call it once with good values and once with 0, and read the panic message and its location."

x = P.eg("9.3")
P.sub(x, "code", '    println!("{:?}", Guess::new(50).map(|g| g.value()));', '    let guess = Guess::new(50).expect("50 is between 1 and 100");\n    println!("{}", guess.value());')
P.sub(x, "output", "Ok(50)\n", "50\n")
for q in c["checks"].get("9.3", []):
    if "Guess::new(50).map" in q.get("code", ""):
        q.update({"line": 20, "code": 'println!("{}", guess.value());', "options": ["50", "Ok(50)", "51"],
                  "explain": "It prints 50: `expect` took the Guess out of `Ok`, and `value()` reads the number. Open the output above to see it with the rest of the program."})

x = P.ex_by_title("9.3", "A type that can only hold valid values")
P.sub(x, "code", "        let n = text.trim().trim_end_matches('%').parse::<u32>().map_err(|_| PercentError::NotANumber(text.to_string()))?;",
      "        let n = match text.trim().trim_end_matches('%').parse::<u32>() {\n            Ok(n) => n,\n            Err(_) => return Err(PercentError::NotANumber(text.to_string())),\n        };")

# ------------------------------------------------------------------ chapter 10
e = P.strip_tests("10.2a")
e["solution"] = """trait Describe {
    fn describe(&self) -> String;
}

struct Dog { name: String }
struct Car { model: String, year: u16 }

impl Describe for Dog {
    fn describe(&self) -> String { format!("a dog called {}", self.name) }
}
impl Describe for Car {
    fn describe(&self) -> String { format!("a {} {}", self.year, self.model) }
}
impl Describe for i32 {
    fn describe(&self) -> String { format!("the number {self}") }
}

fn print_description(item: &impl Describe) {
    println!("{}", item.describe());
}

fn describe_twice(x: &impl Describe) -> String {
    format!("{0}; {0}", x.describe())
}

fn main() {
    let d = Dog { name: "Rex".into() };
    let c = Car { model: "Civic".into(), year: 2019 };
    print_description(&d);
    print_description(&c);
    print_description(&42);
    println!("{}", describe_twice(&7));
}"""
e["hints"] = ["impl Describe for i32 is allowed because the trait is yours.", "&impl Describe accepts a reference to any type that implements the trait.", "describe_twice can call x.describe() and put the text in twice with format!(\"{0}; {0}\", ...)."]
e["explain"] = "Each call to print_description is compiled for the concrete type it receives, so the trait costs nothing at run time. Keeping values of different types in one list needs trait objects, which chapter 18 covers."
r = P.row("10.2a"); r["p"] = "Define trait Describe { fn describe(&self) -> String; } and implement it for a Dog struct, a Car struct and for i32. Write fn print_description(item: &impl Describe) that prints one description and call it for each, plus fn describe_twice(x: &impl Describe) -> String."

x = P.ex_by_title("10.4", "All three in one signature")
P.sub(x, "code", """fn best_match<'a, Item, F>(items: &'a [Item], score: F) -> Option<&'a Item>
where
    F: Fn(&Item) -> i64,
{
    items.iter().max_by_key(|item| score(item))
}""", """fn largest<'a, T>(items: &'a [T]) -> Option<&'a T>
where
    T: PartialOrd,
{
    let mut best: Option<&T> = None;
    for item in items {
        match best {
            Some(b) if b >= item => {}                    // keep the one we have
            _ => best = Some(item),
        }
    }
    best
}""")
P.sub(x, "code", """    println!("{:?}", best_match(&words, |w| w.len() as i64));
    println!("{:?}", best_match(&[3, -9, 7, 1], |n: &i32| -(*n as i64).abs()));""", """    println!("{:?}", largest(&words));
    println!("{:?}", largest(&[3, -9, 7, 1]));""")
P.sub(x, "output", 'Some("rooibos")\nSome(1)', 'Some("tea")\nSome(7)')
P.sub(x, "note", "`best_match` borrows from a slice of any item type and takes a scoring closure: the second call finds the number closest to zero.",
      "`largest` borrows from a slice of any type that can be compared and returns a reference into it; words compare alphabetically, so \"tea\" is the largest.")
x["check"] = {"kind": "predict", "q": "`largest(&[-7, 3, 1, -2])` returns a reference to the biggest item. What is printed?",
              "options": ["`Some(-2)`", "`Some(1)`", "`Some(-7)`", "`Some(3)`"], "answer": 3,
              "explain": "`PartialOrd` compares the numbers directly, so 3 is the largest. The result is an Option because the slice could be empty."}

e = P.strip_tests("10.4a")
e["solution"] = """trait Score {
    fn score(&self) -> u32;
}

impl Score for &str {
    fn score(&self) -> u32 {
        self.len() as u32
    }
}

struct Person { name: &'static str, age: u32 }

impl Score for Person {
    fn score(&self) -> u32 {
        self.age
    }
}

fn best<'a, T: Score>(items: &'a [T]) -> Option<&'a T> {
    let mut best: Option<&T> = None;
    for item in items {
        let better = match best {
            None => true,
            Some(b) => item.score() > b.score(),
        };
        if better {
            best = Some(item);
        }
    }
    best
}

fn main() {
    let words = ["ox", "giraffe", "cat"];
    println!("{:?}", best(&words));
    let people = [Person { name: "Ada", age: 36 }, Person { name: "Grace", age: 85 }];
    match best(&people) {
        Some(p) => println!("{}", p.name),
        None => println!("nobody"),
    }
}"""
e["hints"] = ["Loop over items keeping the best item so far in an Option<&T>.", "Compare item.score() with the best so far: the bound T: Score is what lets you call score on any T.", "Return None for an empty slice; the lifetime 'a promises the result points into items."]
e["explain"] = "The bound T: Score lets one function serve words and people alike, and the lifetime 'a says the answer borrows from the slice you passed in. Lesson 13.1 shows a shorter way to pass the scoring rule: as a closure."
r = P.row("10.4a"); r["t"] = "The best by a score"
r["p"] = "Define trait Score { fn score(&self) -> u32; }, implement it for &str (its length) and for a Person struct (its age), and write fn best<'a, T: Score>(items: &'a [T]) -> Option<&'a T> that returns the item with the highest score. Use it to find the longest word and the oldest person."

e = P.strip_tests("10.4b")
P.sub(e, "solution", """    items.iter().map(|i| i.summarize()).collect::<Vec<_>>().join("\\n")""", """    let mut out = String::new();
    for (i, item) in items.iter().enumerate() {
        if i > 0 {
            out.push('\\n');
        }
        out.push_str(&item.summarize());
    }
    out""")
e["hints"] = ["Define the trait with fn summarize(&self) -> String.", "Walk the items with enumerate and push a newline before every summary except the first.", "Print the digest of two emails from main."]
e["explain"] = "Because T is a single type parameter, digest accepts a slice of one type at a time. Mixing emails and tweets in one list needs trait objects, which chapter 18 covers."

# ------------------------------------------------------------------ chapter 11
x = P.ex_by_title("11.1", "A tested module with every kind of check")
P.sub(x, "code", """    let (share, extra) = (total_cents / people, total_cents % people);
    (0..people).map(|i| share + u32::from(i < extra)).collect()""", """    let (share, extra) = (total_cents / people, total_cents % people);
    let mut shares = Vec::new();
    for i in 0..people {
        if i < extra {
            shares.push(share + 1);                      // the first `extra` people pay one cent more
        } else {
            shares.push(share);
        }
    }
    shares""")
P.sub(x, "code", """    let (dollars, cents) = text.split_once('.').ok_or(format!("{text:?} has no decimal point"))?;
    let d: u32 = dollars.parse().map_err(|e| format!("dollars: {e}"))?;
    let c: u32 = cents.parse().map_err(|e| format!("cents: {e}"))?;""", """    let Some((dollars, cents)) = text.split_once('.') else {
        return Err(format!("{text:?} has no decimal point"));
    };
    let d: u32 = match dollars.parse() {
        Ok(d) => d,
        Err(e) => return Err(format!("dollars: {e}")),
    };
    let c: u32 = match cents.parse() {
        Ok(c) => c,
        Err(e) => return Err(format!("cents: {e}")),
    };""")
P.sub(x, "code", """        let shares = split_bill(101, 4);
        assert!(shares.iter().max().unwrap() - shares.iter().min().unwrap() <= 1);""", """        let mut shares = split_bill(101, 4);
        shares.sort();
        assert!(shares[shares.len() - 1] - shares[0] <= 1, "shares were {shares:?}");""")
lines = x["code"].split("\n")
ln = next(i for i, l in enumerate(lines) if "assert_eq!(split_bill(10, 3)" in l) + 1
import re
x["output"] = re.sub(r"panicked at lib\.rs:\d+:9:", f"panicked at lib.rs:{ln}:9:", x["output"])

x = P.ex_by_title("11.2", "Ignored tests and captured output")
P.sub(x, "code", """pub fn is_prime(n: u64) -> bool {
    n >= 2 && (2..).take_while(|d| d * d <= n).all(|d| n % d != 0)
}""", """pub fn is_prime(n: u64) -> bool {
    if n < 2 {
        return false;
    }
    let mut d = 2;
    while d * d <= n {
        if n % d == 0 {
            return false;
        }
        d += 1;
    }
    true
}""")
P.sub(x, "code", "        let found: Vec<u64> = (1..30).filter(|&n| is_prime(n)).collect();", "        let mut found = Vec::new();\n        for n in 1..30 {\n            if is_prime(n) {\n                found.push(n);\n            }\n        }")

# ------------------------------------------------------------------ chapter 12
MATCH_BUILD = """    let config = match Config::build(&args) {
        Ok(config) => config,
        Err(err) => {
            println!("Problem parsing arguments: {err}");
            std::process::exit(1);
        }
    };"""
x = P.eg("12.2")
P.sub(x, "code", """    let config = Config::build(&args).unwrap_or_else(|err| {
        println!("Problem parsing arguments: {err}");
        std::process::exit(1);
    });""", MATCH_BUILD)
P.sub(x, "note", "unwrap_or_else takes a closure that runs on the error, a feature Chapter 13 explains.", "The match on Config::build prints the problem and exits; the book writes the same step with unwrap_or_else and a closure, which lesson 13.1 explains.")

x = P.ex_by_title("12.2", "Config, run and a thin main")
P.sub(x, "code", """    for line in contents.lines().filter(|l| l.contains(&config.query)) {
        println!("{line}");
    }""", """    for line in contents.lines() {
        if line.contains(&config.query) {
            println!("{line}");
        }
    }""")
P.sub(x, "code", "    let args: Vec<String> = args.iter().map(|s| s.to_string()).collect();", "    let mut owned: Vec<String> = Vec::new();\n    for a in args {\n        owned.push(a.to_string());               // real main gets Strings from env::args()\n    }\n    let args = owned;")

x = P.ex_by_title("12.2", "The same pieces with unwrap_or_else and process::exit")
if x:
    x["title"] = "The same pieces with match and process::exit"
    x["code"] = """use std::process;

struct Config {
    query: String,
}

impl Config {
    fn build(args: &[String]) -> Result<Config, &'static str> {
        if args.len() < 2 {
            return Err("missing QUERY");
        }
        Ok(Config { query: args[1].clone() })
    }
}

fn main() {
    let args: Vec<String> = vec!["minigrep".to_string(), "rust".to_string()];
    let config = match Config::build(&args) {
        Ok(config) => config,
        Err(err) => {
            eprintln!("Problem parsing arguments: {err}");
            process::exit(1);
        }
    };
    println!("searching for {:?}", config.query);
}"""
    x["note"] = "The `Err` arm prints to standard error and calls `process::exit`, which never returns (its type is `!`). So that arm doesn't need to produce a Config, and `config` is a plain `Config` afterwards. The book writes the same step with `unwrap_or_else` and a closure; lesson 13.1 explains closures and that shorter form."
    x["check"] = {"kind": "concept", "q": "The `Ok` arm gives back a Config. Why can the `Err` arm end with `process::exit(1)` instead?",
                  "options": ["`process::exit` never returns (its type is `!`), so that arm never has to produce a Config.", "`process::exit` returns a default Config.", "The `Err` arm is never compiled.", "A match arm may give back any type it likes."],
                  "answer": 0, "explain": "The never type `!` can stand in for any type, because code after it can't run. So every arm that does finish gives a Config, and `config` has that type."}

e = P.exercise("12.2b")
P.sub(e, "solution", """    let contents = fs::read_to_string(&config.file_path)
        .map_err(|e| format!("cannot read {}: {e}", config.file_path))?;
    for line in contents.lines().filter(|l| l.contains(&config.query)) {
        println!("{line}");
    }""", """    let contents = match fs::read_to_string(&config.file_path) {
        Ok(text) => text,
        Err(e) => return Err(Box::from(format!("cannot read {}: {e}", config.file_path))),
    };
    for line in contents.lines() {
        if line.contains(&config.query) {
            println!("{line}");
        }
    }""")
e["hints"] = ['The io::Error message is "No such file or directory (os error 2)" or similar.', 'Match on fs::read_to_string(&config.file_path); in the Err(e) arm, return your own message that names the file.', "Box::from(a String) turns your message into the Box<dyn Error> that run returns."]
e["explain"] = "Matching on the error lets you add context such as the file name before returning it. Lesson 13.1 shows the shorter map_err(|e| ...) form, and Track 2 introduces the anyhow crate, which does this with .context(\"...\")."

SEARCH = """pub fn search<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    let mut results = Vec::new();
    for line in contents.lines() {
        if line.contains(query) {
            results.push(line);
        }
    }
    results
}"""
SEARCH_CI = """pub fn search_case_insensitive<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    let query = query.to_lowercase();
    let mut results = Vec::new();
    for line in contents.lines() {
        if line.to_lowercase().contains(&query) {
            results.push(line);
        }
    }
    results
}"""
x = P.ex_by_title("12.3", "Without the lifetime the compiler cannot tell what the result borrows")
P.sub(x, "code", """pub fn search(query: &str, contents: &str) -> Vec<&str> {
    contents.lines().filter(|l| l.contains(query)).collect()
}""", SEARCH.replace("<'a>", "").replace("&'a str", "&str"))

e = P.exercise("12.3a")
P.sub(e, "solution", """pub fn search<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    contents.lines().filter(|l| l.contains(query)).collect()
}""", SEARCH)
e["hints"] = ["Write the test first and watch it fail to compile, then add the function.", "You can reuse search and call .len() on the result.", "Or count directly: loop over contents.lines() and add 1 for each line that contains query."]

e = P.exercise("12.3b")
P.sub(e, "solution", """    contents
        .lines()
        .enumerate()
        .filter(|(_, line)| line.contains(query))
        .map(|(i, line)| (i + 1, line))
        .collect()""", """    let mut results = Vec::new();
    for (i, line) in contents.lines().enumerate() {
        if line.contains(query) {
            results.push((i + 1, line));
        }
    }
    results""")
e["explain"] = "This is grep -n. Lesson 13.2 writes the same function as one iterator chain with enumerate, filter and map; compare the two then."

x = P.ex_by_title("12.4", "Both searches, tested, and a config that reads the environment")
P.sub(x, "code", """pub fn search<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    contents.lines().filter(|line| line.contains(query)).collect()
}""", SEARCH)
P.sub(x, "code", """pub fn search_case_insensitive<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    let query = query.to_lowercase();
    contents.lines().filter(|line| line.to_lowercase().contains(&query)).collect()
}""", SEARCH_CI)

e = P.exercise("12.4a")
P.sub(e, "solution", """pub fn search<'a>(q: &str, c: &'a str) -> Vec<&'a str> {
    c.lines().filter(|l| l.contains(q)).collect()
}

pub fn search_case_insensitive<'a>(q: &str, c: &'a str) -> Vec<&'a str> {
    let q = q.to_lowercase();
    c.lines().filter(|l| l.to_lowercase().contains(&q)).collect()
}""", SEARCH + "\n\n" + SEARCH_CI)
P.sub(e, "solution", """    let config = Config::build(&args).unwrap_or_else(|err| {
        eprintln!("Problem parsing arguments: {err}");
        process::exit(1);
    });""", """    let config = match Config::build(&args) {
        Ok(config) => config,
        Err(err) => {
            eprintln!("Problem parsing arguments: {err}");
            process::exit(1);
        }
    };""")

e = P.exercise("12.4b")
P.sub(e, "solution", """        let flag = args.iter().skip(1).any(|a| a == "-i" || a == "--ignore-case");
        let positional: Vec<&String> = args.iter().skip(1).filter(|a| !a.starts_with('-')).collect();""", """        let mut flag = false;
        let mut positional: Vec<&String> = Vec::new();
        for a in &args[1..] {
            if a == "-i" || a == "--ignore-case" {
                flag = true;
            } else if !a.starts_with('-') {
                positional.push(a);
            }
        }""")
P.sub(e, "solution", """    fn args(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }""", """    fn args(v: &[&str]) -> Vec<String> {
        let mut out = Vec::new();
        for s in v {
            out.push(s.to_string());
        }
        out
    }""")
e["hints"] = ["Walk the arguments after the program name (&args[1..]): a -i or --ignore-case turns the flag on, anything else not starting with - is positional.",
              "The two positional arguments are the query and the path; fewer than two is an error.",
              "Pass the environment value in as a parameter so tests do not depend on the real environment: build(args, env_ignore: bool)."]

P.save()
print("page part 2 done")

# 7.1: no mod/pub before lesson 7.2
P2 = Page(sys.argv[1])
x = P2.ex_by_title("7.1", "A library function and a thin main in one file")
if "mod toolkit" in x["code"]:
    x["code"] = """// In a real project, Stats and analyse live in src/lib.rs and main in src/main.rs.
struct Stats {
    words: usize,
    longest: String,
}

fn analyse(text: &str) -> Stats {
    let mut words = 0;
    let mut longest = "";
    for word in text.split_whitespace() {
        words += 1;
        if word.len() > longest.len() {
            longest = word;
        }
    }
    Stats { words, longest: longest.to_string() }
}

fn main() {
    // main only gathers input and prints; the logic lives in the "library" part above
    let text = "packages contain crates and crates contain modules";
    let stats = analyse(text);
    println!("{} words, longest: {}", stats.words, stats.longest);
}"""
    x["note"] = "The top of the file stands in for `src/lib.rs` so the example fits in one file, but the shape is the professional one: `analyse` is testable logic with no printing, and `main` only connects input and output. Splitting it into `lib.rs` and `main.rs` changes the file layout, plus the `pub` keyword that lets `main.rs` reach into the library, which lesson 7.2 introduces."
    P2.save()
