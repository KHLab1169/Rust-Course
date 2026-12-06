/* Rust course: animations for Track 2 and the portfolio projects (flow and codeflow shorthands). */
(function () {
  var K = function (s) {
    return '<span class="k">' + s + "</span>";
  };
  var Cm = function (s) {
    return '<span class="c">' + s + "</span>";
  };
  var C = function (s) {
    return "<code>" + s + "</code>";
  };
  var F = ANIM.flow,
    CF = ANIM.codeflow;
  var Q = function (q, opts, why) {
    return [q, opts, 0, why];
  };

  F("A1.1", "What Rust trades for what", [
    {
      ch: "Safety",
      c: "Memory safety without a garbage collector",
      t: "gain",
      b: "no use-after-free, no null crashes, checked at compile time",
    },
    {
      ch: "Speed",
      c: "C-like speed and no data races in safe code",
      t: "gain",
      b: "the compiler proves threads can't race",
    },
    {
      ch: "Cost",
      c: "The price: a learning curve and longer compiles",
      t: "cost",
      b: "the compiler asks more questions up front",
      lo: true,
    },
    {
      ch: "Toolchain",
      c: "A professional setup",
      t: "tools",
      b: "rustup · cargo · rust-analyzer · clippy · rustfmt",
      q: Q(
        "When are Rust's memory-safety checks done?",
        ["At compile time", "At run time by a GC", "Only in debug builds"],
        "The borrow checker runs during compilation; nothing is added at run time.",
      ),
    },
  ]);
  F("A1.2", "Core syntax, in one breath", [
    {
      ch: "Immutable",
      c: "Immutable by default, explicit signatures, expression-oriented",
      t: "basics",
      b: "let x = 5; fn f(a: i32) -&gt; i32 { a + 1 }",
    },
    {
      ch: "Ownership",
      c: "One owner; moves and borrows",
      t: "rules",
      b: "many &amp;T or one &amp;mut T, never both",
    },
    {
      ch: "Errors",
      c: "Option and Result instead of null and exceptions",
      t: "types",
      b: "? passes an error up to the caller",
      lo: true,
      q: Q(
        "You need to change a value through a reference. Which do you take?",
        ["&mut T", "&T", "T by copy"],
        "Only a mutable borrow allows changes.",
      ),
    },
  ]);
  F("A1.3", "Structs for 'and', enums for 'or'", [
    { ch: "Struct", c: "A struct has all its fields at once", t: "and", b: "User { name, email, active }" },
    {
      ch: "Enum",
      c: "An enum is exactly one of its variants",
      t: "or",
      b: "Payment::Card { last4 } | Payment::Cash",
    },
    {
      ch: "Exhaustive",
      c: "Add a variant and every match that misses it stops compiling",
      t: "safety",
      b: "illegal states can't be represented",
      lo: true,
      q: Q(
        "You add Payment::Voucher. What happens to old matches?",
        ["They fail to compile until handled", "They ignore it", "They panic at run time"],
        "Exhaustiveness turns a new variant into a to-do list from the compiler.",
      ),
    },
  ]);
  CF(
    "A2.1",
    "Vec grows; VecDeque is the queue",
    [
      K("let mut") + " v = Vec::with_capacity(100);",
      "v.push(1); v.pop();",
      K("let mut") + " q = VecDeque::new();",
      "q.push_back(1); q.pop_front();",
      "v.retain(|x| *x &gt; 0);",
    ],
    [
      {
        ch: "Capacity",
        c: "push is amortised O(1); reserve when you know the size",
        hi: 0,
        t: "growth",
        b: "when full, Vec reallocates to double capacity",
      },
      { ch: "Stack", c: "A Vec is a stack: push and pop at the end", hi: 1 },
      {
        ch: "Queue",
        c: "VecDeque is fast at both ends",
        hi: 3,
        q: Q(
          "Why not Vec::remove(0) for a queue?",
          ["It shifts every element: O(n)", "It's unsafe", "It panics"],
          "VecDeque pops from the front in O(1).",
        ),
      },
      { ch: "retain", c: "retain keeps only what passes a test", hi: 4 },
    ],
  );
  F("A2.2", "HashMap, HashSet and hashing", [
    {
      ch: "Keys",
      c: "Keys need consistent Eq and Hash: derive them",
      t: "derive",
      b: "#[derive(PartialEq, Eq, Hash)] struct Point { x: i32, y: i32 }",
    },
    {
      ch: "Sets",
      c: "HashSet deduplicates and does set algebra",
      t: "HashSet",
      b: "a.union(&amp;b), a.intersection(&amp;b), a.difference(&amp;b)",
    },
    {
      ch: "Order",
      c: "Iteration order is arbitrary: sort for stable output",
      t: "output",
      b: "collect into a Vec and sort",
      lo: true,
      q: Q(
        "Will a HashMap iterate in insertion order?",
        ["No", "Yes", "Only for strings"],
        "Hash order depends on hashes, which also change between runs.",
      ),
    },
  ]);
  F("A2.3", "Sorted maps and the heap", [
    {
      ch: "BTreeMap",
      c: "Keys kept sorted, with range queries",
      t: "BTreeMap",
      b: "map.range(10..20): every key from 10 to 19",
    },
    {
      ch: "Deterministic",
      c: "Iteration is always in key order",
      t: "cost",
      b: "O(log n) per operation, versus O(1) average for HashMap",
    },
    {
      ch: "BinaryHeap",
      c: "BinaryHeap pops the largest first",
      t: "priority queue",
      b: "wrap in Reverse(x) to pop the smallest",
      lo: true,
      q: Q(
        "You need the 5 most urgent tasks repeatedly. Which collection?",
        ["BinaryHeap", "Vec, sorted each time", "HashMap"],
        "A heap gives the top item in O(log n).",
      ),
    },
  ]);
  F("A3.1", "Stack, heap and what a move copies", [
    {
      ch: "Stack",
      c: "Stack frames are fast and fixed-size",
      t: "stack",
      b: "integers, the String header (pointer, length, capacity)",
    },
    {
      ch: "Heap",
      c: "The heap holds data whose size is known only at run time",
      t: "heap",
      b: "the String's actual bytes",
    },
    {
      ch: "Move",
      c: "A move copies the 24-byte header, never the heap data",
      t: "move",
      b: "and the old variable is no longer usable, so nothing is freed twice",
      lo: true,
      q: Q(
        "let b = a; for a 1 MB String copies how much?",
        ["24 bytes (the header)", "1 MB", "Nothing at all"],
        "Only the pointer, length and capacity move; the buffer stays put.",
      ),
    },
  ]);
  CF(
    "A3.2",
    "Borrowing patterns that work",
    [
      "let Point { x, y } = &amp;mut p; *x += 1; *y += 1;",
      "let old = std::mem::take(&amp;mut self.buf);",
      "let first = self.items.first().cloned();",
    ],
    [
      {
        ch: "Fields",
        c: "Destructuring borrows fields separately",
        hi: 0,
        t: "disjoint",
        b: "two &amp;mut to different fields are fine",
      },
      {
        ch: "mem::take",
        c: "Move a value out, leaving the default behind",
        hi: 1,
        t: "take",
        b: "self.buf is now empty, and you own the old contents",
        q: Q(
          "What does mem::take leave in self.buf for a Vec?",
          ["An empty Vec", "Nothing: it's moved", "The same Vec"],
          "take swaps in Default::default(), which for Vec is empty.",
        ),
      },
      { ch: "Clone small", c: "Clone a small value to end a borrow early", hi: 2 },
    ],
  );
  CF(
    "A3.3",
    "Lifetimes that borrow independently",
    [
      K("struct") + " Parser&lt;'src, 'cfg&gt; {",
      "    text: &amp;'src str,",
      "    config: &amp;'cfg Config,",
      "}",
      K("fn") + " next_word(&amp;" + K("mut self") + ") -&gt; &amp;'src str { … }",
    ],
    [
      {
        ch: "Two lifetimes",
        c: "Two borrows, two lifetimes",
        hi: 0,
        t: "independent",
        b: "the text and the config may live for different spans",
      },
      {
        ch: "Return",
        c: "next_word returns a slice of the text, not of the parser",
        hi: 4,
        q: Q(
          "Can the word outlive the Parser?",
          ["Yes, it borrows the text, tagged 'src", "No", "Only with clone"],
          "The return type ties the result to 'src, not to &mut self.",
        ),
      },
    ],
  );
  CF(
    "A4.1",
    "An error enum by hand",
    [
      K("enum") + " ConfigError {",
      "    Missing(String),",
      "    Bad { key: String, source: ParseIntError },",
      "}",
      K("impl") + " fmt::Display " + K("for") + " ConfigError { … }",
      K("impl") + " Error " + K("for") + " ConfigError { " + K("fn") + " source(&amp;" + K("self") + ") … }",
      K("impl") + " From&lt;io::Error&gt; " + K("for") + " ConfigError { … }",
    ],
    [
      { ch: "Variants", c: "One variant per failure, so callers can match", hi: 1 },
      { ch: "Display", c: "Display gives the message", hi: 4 },
      { ch: "source", c: "source() links to the underlying cause", hi: 5 },
      {
        ch: "From",
        c: "From impls let ? convert other errors automatically",
        hi: 6,
        q: Q(
          "What lets ? turn an io::Error into a ConfigError?",
          ["impl From<io::Error>", "Display", "source()"],
          "? calls From::from on the error.",
        ),
      },
    ],
  );
  CF(
    "A4.2",
    "thiserror writes it for you",
    [
      "#[derive(Debug, thiserror::Error)]",
      K("enum") + " ConfigError {",
      '    #[error("missing key {0}")] Missing(String),',
      '    #[error("bad number")] Bad(#[from] ParseIntError),',
      "}",
    ],
    [
      {
        ch: "derive",
        c: "One derive generates Display, Error and From",
        hi: 0,
        t: "cost",
        b: "plain generated code: nothing at run time",
      },
      { ch: "#[error]", c: "#[error] is the Display message", hi: 2 },
      {
        ch: "#[from]",
        c: "#[from] adds the From impl and source",
        hi: 3,
        q: Q(
          "Who should use thiserror?",
          ["Libraries, whose callers match on errors", "Only binaries", "Nobody in production"],
          "Typed errors suit libraries; applications often prefer anyhow.",
        ),
      },
    ],
  );
  CF(
    "A4.3",
    "anyhow: context from intent to cause",
    [
      K("fn") + " main() -&gt; anyhow::Result&lt;()&gt; {",
      "    " + K("let") + " text = fs::read_to_string(&amp;path)",
      '        .with_context(|| format!("reading {path}"))?;',
      '    ensure!(!text.is_empty(), "config is empty");',
      "}",
    ],
    [
      { ch: "One type", c: "anyhow::Result accepts any error", hi: 0 },
      {
        ch: "Context",
        c: "with_context adds what you were trying to do",
        hi: 2,
        t: "what the user sees",
        b: "Error: reading app.toml<br>Caused by: No such file or directory (os error 2)",
      },
      {
        ch: "ensure",
        c: "ensure! and bail! return errors in one line",
        hi: 3,
        q: Q(
          "Who should use anyhow?",
          ["Applications", "Libraries", "Only tests"],
          "Applications report errors; libraries let callers match them.",
        ),
      },
    ],
  );
  CF(
    "A5.1",
    "Bounds, associated types, conditional impls",
    [
      K("fn") + " total&lt;I&gt;(items: I) -&gt; i64",
      K("where"),
      "    I: IntoIterator&lt;Item = i64&gt;,",
      "{ items.into_iter().sum() }",
      K("impl") + "&lt;T: Display&gt; Pair&lt;T&gt; { " + K("fn") + " show(&amp;" + K("self") + ") {…} }",
    ],
    [
      {
        ch: "IntoIterator",
        c: "Accept anything iterable",
        hi: 2,
        t: "callers",
        b: "total(vec![1, 2]) · total([3, 4]) · total(0..10)",
      },
      { ch: "Item =", c: "Constrain the associated type in the where clause", hi: 2 },
      {
        ch: "Conditional",
        c: "Methods that exist only when the bound holds",
        hi: 4,
        q: Q(
          "Does Pair<Vec<u8>> have show()?",
          ["No, Vec<u8> isn't Display", "Yes", "Only in tests"],
          "The impl block applies only when T: Display.",
        ),
      },
    ],
  );
  CF(
    "A5.2",
    "Conversion traits",
    [
      K("impl") + " From&lt;Celsius&gt; " + K("for") + " Fahrenheit { … }",
      K("let") + " f: Fahrenheit = c.into();",
      K("impl") + " TryFrom&lt;i32&gt; " + K("for") + " Percent { " + K("type") + " Error = String; … }",
      K("let") + ' p: Point = "3,4".parse()?; ' + Cm("// FromStr"),
    ],
    [
      { ch: "From/Into", c: "Write From, get Into for free", hi: 1 },
      {
        ch: "TryFrom",
        c: "TryFrom for conversions that can fail",
        hi: 2,
        t: "Percent",
        b: "Percent::try_from(250) → Err",
      },
      {
        ch: "FromStr",
        c: "FromStr makes .parse() work for your type",
        hi: 3,
        q: Q(
          "You implement From<A> for B. What else do you get?",
          ["Into<B> for A", "From<B> for A", "Display"],
          "The standard library has a blanket impl of Into from From.",
        ),
      },
    ],
  );
  CF(
    "A5.3",
    "Types that carry information for free",
    [
      K("struct") + " Meters; " + K("struct") + " Feet;",
      K("struct") + " Length&lt;U&gt; { value: f64, unit: PhantomData&lt;U&gt; }",
      K("fn") + " add(a: Length&lt;Meters&gt;, b: Length&lt;Meters&gt;) -&gt; Length&lt;Meters&gt;",
      "add(m, ft)" + Cm(" // error: expected Meters, found Feet"),
    ],
    [
      { ch: "Markers", c: "Zero-sized marker types", hi: 0, t: "size", b: "Meters and Feet take no memory" },
      { ch: "PhantomData", c: "PhantomData records the unit in the type", hi: 1 },
      {
        ch: "Safety",
        c: "Mixing units is now a compile error",
        hi: 3,
        q: Q(
          "How much bigger is Length<Meters> than an f64?",
          ["Not at all", "8 bytes", "16 bytes"],
          "PhantomData is zero-sized; the unit exists only for the compiler.",
        ),
      },
    ],
  );
  F("A6.1", "Visibility, precisely", [
    {
      ch: "Levels",
      c: "From most open to most closed",
      t: "pub levels",
      b: "pub · pub(crate) · pub(super) · private",
    },
    {
      ch: "Minimal",
      c: "Keep the public API small and stable",
      t: "rule",
      b: "everything public is a promise",
    },
    {
      ch: "Re-exports",
      c: "Preludes and re-exports shape what users import",
      t: "lib.rs",
      b: "pub use crate::model::{User, Order};",
      lo: true,
      q: Q(
        "A helper is used across modules but not by users. Which visibility?",
        ["pub(crate)", "pub", "private"],
        "pub(crate) shares it inside the crate without making it a public promise.",
      ),
    },
  ]);
  F("A6.2", "Dependencies and features", [
    {
      ch: "Versions",
      c: "Ranges in Cargo.toml, exact versions in Cargo.lock",
      t: "SemVer",
      b: 'serde = "1.0" means ≥1.0.0 and <2.0.0',
    },
    {
      ch: "Inspect",
      c: "cargo update and cargo tree",
      t: "tools",
      b: "why is this crate here? cargo tree -i name",
    },
    {
      ch: "Kinds",
      c: "Dev and build dependencies",
      t: "[dev-dependencies]",
      b: "test-only crates never ship",
    },
    {
      ch: "Features",
      c: "Optional features turn on extra code",
      t: "features",
      b: 'tokio = { version = "1", features = ["full"] }',
      lo: true,
      q: Q(
        "Does a [dev-dependencies] crate end up in your published binary?",
        ["No", "Yes", "Only in release"],
        "Dev dependencies are only for tests, examples and benchmarks.",
      ),
    },
  ]);
  CF(
    "A6.3",
    "rustdoc: links and tested examples",
    [
      "/// Parses a [`Config`] from TOML.",
      "///",
      "/// ```",
      "/// # fn main() -&gt; Result&lt;(), Box&lt;dyn std::error::Error&gt;&gt; {",
      '/// let c = mylib::parse("port = 80")?;',
      "/// # Ok(()) }",
      "/// ```",
    ],
    [
      { ch: "Links", c: "Intra-doc links are checked references", hi: 0 },
      { ch: "Doc tests", c: "Every example runs as a test", hi: 4 },
      {
        ch: "Hidden lines",
        c: "Lines starting with # run but don't show",
        hi: 3,
        q: Q(
          "Why the hidden fn main returning Result?",
          ["So the example can use ?", "Style", "rustdoc requires main"],
          "? needs a function that returns Result.",
        ),
      },
    ],
  );
  F("A7.1", "RwLock, Condvar and lazy statics", [
    {
      ch: "RwLock",
      c: "Many readers, or one writer",
      t: "RwLock",
      b: "read() for lookups, write() for updates",
    },
    {
      ch: "Condvar",
      c: "Sleep until a condition changes",
      t: "Condvar",
      b: "wait_while handles spurious wake-ups",
    },
    {
      ch: "Lazy",
      c: "Initialise a global once, on first use",
      t: "LazyLock",
      b: "static CONFIG: LazyLock<Config> = LazyLock::new(load);",
      lo: true,
      q: Q(
        "When does a RwLock beat a Mutex?",
        ["Many reads, few writes", "Many writes", "Always"],
        "Readers can share; a Mutex serialises everyone.",
      ),
    },
  ]);
  F("A7.2", "Atomics and memory ordering", [
    {
      ch: "Atomics",
      c: "Shared counters and flags without locks",
      t: "AtomicU64",
      b: "hits.fetch_add(1, Ordering::Relaxed)",
    },
    {
      ch: "CAS",
      c: "compare_exchange: change only if it still holds the expected value",
      t: "core ops",
      b: "fetch_add · swap · compare_exchange",
    },
    {
      ch: "Ordering",
      c: "Relaxed for counters; Acquire/Release to publish data",
      t: "ordering",
      b: "Release when writing a ready flag, Acquire when reading it",
      lo: true,
      q: Q(
        "A plain statistics counter needs which ordering?",
        ["Relaxed", "SeqCst", "Acquire"],
        "Nothing else depends on the order of counter updates.",
      ),
    },
  ]);
  CF(
    "A7.3",
    "rayon: one word for parallel",
    [K("let") + " total: u64 = files", "    .par_iter()", "    .map(|f| count_words(f))", "    .sum();"],
    [
      {
        ch: "par_iter",
        c: "par_iter turns the chain parallel",
        hi: 1,
        t: "work stealing",
        b: "idle threads take work from busy ones",
      },
      { ch: "Same adaptors", c: "The same map, filter and sum", hi: 2 },
      {
        ch: "Safety",
        c: "The compiler rejects closures that would race",
        hi: 3,
        q: Q(
          "The closure pushes to a shared Vec without a lock. What happens?",
          ["It doesn't compile", "Data race at run time", "rayon locks it for you"],
          "Send/Sync rules stop the race at compile time.",
        ),
      },
    ],
  );
  CF(
    "A8.1",
    "Tasks, JoinSet and blocking work",
    [
      K("let mut") + " set = JoinSet::new();",
      K("for") + " url " + K("in") + " urls { set.spawn(fetch(url)); }",
      K("while let") + " Some(res) = set.join_next().await { … }",
      "tokio::task::spawn_blocking(|| hash_big_file());",
    ],
    [
      { ch: "spawn", c: "Tasks are cheap: spawn one per URL", hi: 1 },
      {
        ch: "join_next",
        c: "Results arrive as tasks finish",
        hi: 2,
        t: "drop",
        b: "dropping the JoinSet aborts unfinished tasks",
      },
      {
        ch: "Blocking",
        c: "Never block a runtime worker; use spawn_blocking",
        hi: 3,
        q: Q(
          "Why not hash a big file directly in an async task?",
          ["It blocks a worker thread other tasks need", "It's slower", "It doesn't compile"],
          "Async workers must keep polling; CPU work goes to the blocking pool.",
        ),
      },
    ],
  );
  CF(
    "A8.2",
    "An async TCP server",
    [
      K("let") + ' listener = TcpListener::bind("127.0.0.1:8080").await?;',
      K("loop") + " {",
      "    " + K("let") + " (sock, _) = listener.accept().await?;",
      "    tokio::spawn(handle(sock));",
      "}",
    ],
    [
      { ch: "accept", c: "Accept connections in a loop", hi: 2 },
      {
        ch: "spawn",
        c: "One task per connection",
        hi: 3,
        t: "handle",
        b: "split into read and write halves; BufReader for lines",
      },
      {
        c: "A slow client only holds up its own task",
        q: Q(
          "What does next_line() return when the client disconnects?",
          ["Ok(None)", "An error always", "An empty string forever"],
          "None marks the end of the stream.",
        ),
      },
    ],
  );
  F("A8.3", "Shared state, limits and shutdown", [
    {
      ch: "Mutexes",
      c: "std Mutex for short sections; Tokio's Mutex across awaits",
      t: "locks",
      b: "never hold a std lock over .await",
    },
    {
      ch: "Semaphore",
      c: "A semaphore caps work in flight",
      t: "rate limit",
      b: "acquire a permit before each request; 10 permits = at most 10 at once",
    },
    {
      ch: "Channels",
      c: "mpsc, oneshot, broadcast and watch connect tasks",
      t: "messages",
      b: "each for a different shape of communication",
    },
    {
      ch: "Shutdown",
      c: "Graceful shutdown: stop accepting, finish, exit",
      t: "signal",
      b: "a broadcast or watch channel tells every task",
      lo: true,
      q: Q(
        "You must call an API at most 5 at a time. Which tool?",
        ["A Semaphore with 5 permits", "A Mutex", "A broadcast channel"],
        "Each request holds a permit; the sixth waits.",
      ),
    },
  ]);
  CF(
    "A9.1",
    "macro_rules! in depth",
    [
      K("macro_rules!") + " max {",
      "    ($x:expr) =&gt; ($x);",
      "    ($x:expr, $($rest:expr),+) =&gt; {{",
      "        " + K("let") + " a = $x; " + K("let") + " b = max!($($rest),+);",
      "        " + K("if") + " a &gt; b { a } " + K("else") + " { b }",
      "    }};",
      "}",
    ],
    [
      {
        ch: "Rules",
        c: "Rules are tried in order",
        hi: 1,
        t: "base case",
        b: "one expression: that's the max",
      },
      {
        ch: "Recursion",
        c: "The second rule calls the macro on the rest",
        hi: 3,
        q: Q(
          "max!(3, 9, 4) expands how many times?",
          ["Three (3 → 2 → 1 arguments)", "Once", "Nine"],
          "Each step peels off one argument until the base case.",
        ),
      },
      { ch: "Hygiene", c: "a and b can't clash with the caller's variables", hi: 4 },
    ],
  );
  F("A9.2", "Procedural macros and custom derive", [
    {
      ch: "Crate",
      c: "Proc macros live in their own crate",
      t: "proc-macro = true",
      b: "they run at compile time",
    },
    {
      ch: "Tokens",
      c: "They transform token streams",
      t: "pipeline",
      b: "syn parses → your code inspects → quote! generates",
    },
    {
      ch: "Derive",
      c: "A custom derive writes an impl for the annotated type",
      t: "#[derive(Builder)]",
      b: "generates CommandBuilder with a setter per field",
      lo: true,
      q: Q(
        "When does a proc macro run?",
        ["During compilation", "At program start", "On every call"],
        "Its output is ordinary Rust code that is then compiled.",
      ),
    },
  ]);
  F("A9.3", "A small DSL with macros", [
    {
      ch: "When",
      c: "Worth it for repeated, structured code",
      t: "use case",
      b: "routes, state machines, test tables",
    },
    {
      ch: "Expand",
      c: "Expand to ordinary Rust, so everything is type-checked",
      t: "rule",
      b: "the DSL is sugar, not a new language",
    },
    {
      ch: "tt munching",
      c: "Process the input one piece at a time",
      t: "technique",
      b: "match the first tokens, recurse on the rest",
      lo: true,
      q: Q(
        "Why expand to ordinary Rust?",
        ["The compiler checks types and borrows as usual", "It is shorter", "Macros can't do otherwise"],
        "Errors in the expanded code are still caught.",
      ),
    },
  ]);
  CF(
    "A10.1",
    "Depend on a small trait; inject a fake",
    [
      K("trait") + " Clock { " + K("fn") + " now(&amp;" + K("self") + ") -&gt; DateTime; }",
      K("struct") + " Fixed(DateTime);",
      K("impl") +
        " Clock " +
        K("for") +
        " Fixed { " +
        K("fn") +
        " now(&amp;" +
        K("self") +
        ") -&gt; DateTime { " +
        K("self") +
        ".0 } }",
      K("fn") + " is_overdue(c: &amp;" + K("impl") + " Clock, due: DateTime) -&gt; bool",
    ],
    [
      { ch: "Trait", c: "The code depends on a tiny trait, not the system clock", hi: 0 },
      {
        ch: "Fake",
        c: "Tests pass a fixed clock",
        hi: 2,
        t: "deterministic",
        b: "is_overdue(&amp;Fixed(jan_15), jan_10) is always true",
      },
      {
        ch: "Injection",
        c: "Generics or trait objects both work",
        hi: 3,
        q: Q(
          "Why not call Utc::now() inside is_overdue?",
          ["Tests couldn't control time", "It's slow", "It doesn't compile"],
          "Injecting the clock makes time-based logic testable.",
        ),
      },
    ],
  );
  CF(
    "A10.2",
    "proptest: rules for all inputs",
    [
      "proptest! {",
      "    #[test]",
      "    " + K("fn") + " round_trip(s " + K("in") + ' ".*") {',
      "        prop_assert_eq!(decode(&amp;encode(&amp;s)), s);",
      "    }",
      "}",
    ],
    [
      { ch: "Property", c: "A rule that must hold for every input", hi: 3 },
      { ch: "Generate", c: "proptest tries hundreds of random strings", hi: 2 },
      {
        ch: "Shrink",
        c: "A failure is shrunk to the smallest example",
        out: 'minimal failing input: s = "\\u{0}"',
        q: Q(
          "Why does shrinking matter?",
          ["A tiny failing input is easy to debug", "It runs faster", "It hides failures"],
          "A 2,000-character failure is hard to read; one character isn't.",
        ),
      },
    ],
  );
  F("A10.3", "tracing, dbg! and benchmarks", [
    {
      ch: "tracing",
      c: "Structured events inside spans",
      t: "tracing",
      b: 'info!(user_id, "login") inside a request span',
    },
    {
      ch: "instrument",
      c: "#[instrument] adds the function's arguments as context",
      t: "macro",
      b: "every event inside carries them",
    },
    {
      ch: "dbg!",
      c: "dbg! for a quick look while debugging",
      t: "quick",
      b: "prints file, line and value; remove before committing",
    },
    {
      ch: "criterion",
      c: "criterion benchmarks with statistics",
      t: "bench",
      b: "reports change and noise between runs",
      lo: true,
      q: Q(
        "What does a span add over a plain log line?",
        ["Context shared by every event inside it", "Colour", "Speed"],
        "Spans group events, e.g. everything in one request.",
      ),
    },
  ]);
  CF(
    "A11.1",
    "serde: derive once, any format",
    [
      "#[derive(Serialize, Deserialize)]",
      '#[serde(rename_all = "camelCase")]',
      K("struct") + " User { user_name: String, #[serde(default)] admin: bool }",
      'serde_json::from_str::&lt;User&gt;(r#"{"userName":"ada"}"#)?',
    ],
    [
      {
        ch: "derive",
        c: "Derive once; every serde format works",
        hi: 0,
        t: "formats",
        b: "JSON, TOML, YAML, MessagePack …",
      },
      { ch: "Attributes", c: "Attributes adapt names and defaults", hi: 1 },
      {
        c: "A missing admin field takes its default",
        hi: 3,
        out: 'User { user_name: "ada", admin: false }',
        q: Q(
          "What would happen without #[serde(default)] on admin?",
          ["Deserialising fails: missing field", "admin = false anyway", "admin = true"],
          "Fields are required unless you give them a default.",
        ),
      },
    ],
  );
  CF(
    "A11.2",
    "clap: the struct is the interface",
    [
      "#[derive(Parser)]",
      K("struct") + " Cli {",
      "    path: PathBuf,",
      "    #[arg(short, long, default_value_t = 10)] top: usize,",
      '    #[arg(long, env = "TOOL_TOKEN")] token: String,',
      "}",
    ],
    [
      { ch: "Parser", c: "A derived struct is both the parser and the docs", hi: 0 },
      { ch: "Types", c: "Types validate: '--top x' is rejected", hi: 3 },
      {
        ch: "env",
        c: "Fall back to an environment variable",
        hi: 4,
        q: Q(
          "What does --help show?",
          ["Usage generated from the struct", "Nothing unless written", "The source"],
          "clap builds help from fields, types and doc comments.",
        ),
      },
    ],
  );
  CF(
    "A11.3",
    "reqwest: one client, typed JSON",
    [
      K("let") + " client = Client::new();",
      K("let") + ' res = client.get(url).query(&amp;[("q", "rust")]).send().await?;',
      K("let") + " res = res.error_for_status()?;",
      K("let") + " body: Search = res.json().await?;",
    ],
    [
      { ch: "Client", c: "Reuse one Client: it pools connections", hi: 0 },
      {
        ch: "Status",
        c: "A 404 is a response, not an error, until you ask",
        hi: 2,
        q: Q(
          "Does send() return Err for a 500?",
          ["No; error_for_status() turns it into one", "Yes", "It panics"],
          "Only network failures are errors; statuses are checked explicitly.",
        ),
      },
      { ch: "json", c: ".json() deserialises into your serde type", hi: 3 },
    ],
  );
  CF(
    "A12.1",
    "axum: routes, extractors, responses",
    [
      K("let") + ' app = Router::new().route("/notes/{id}", get(show));',
      K("async fn") + " show(Path(id): Path&lt;u64&gt;, State(db): State&lt;Db&gt;)",
      "    -&gt; Result&lt;Json&lt;Note&gt;, StatusCode&gt; { … }",
    ],
    [
      { ch: "Router", c: "Paths and methods map to async handlers", hi: 0 },
      {
        ch: "Extractors",
        c: "Extractors turn the request into typed arguments",
        hi: 1,
        t: "validation",
        b: "/notes/abc never reaches show: id must be a u64",
      },
      {
        ch: "Responses",
        c: "Anything IntoResponse can be returned",
        hi: 2,
        q: Q(
          "What does a request to /notes/abc get?",
          ["A 400 from the Path extractor", "show runs with id = 0", "A panic"],
          "Extraction fails before the handler is called.",
        ),
      },
    ],
  );
  F("A12.2", "Databases: rusqlite and sqlx", [
    {
      ch: "rusqlite",
      c: "SQLite embedded, no setup",
      t: "bundled",
      b: 'rusqlite = { version = "…", features = ["bundled"] }',
    },
    {
      ch: "Parameters",
      c: "Parameters prevent injection",
      t: "params",
      b: 'conn.execute("INSERT INTO notes VALUES (?1)", [title])',
    },
    {
      ch: "Rows",
      c: "query_map maps rows into structs",
      t: "mapping",
      b: "|row| Ok(Note { id: row.get(0)?, … })",
    },
    {
      ch: "sqlx",
      c: "sqlx is async and can check queries at compile time",
      t: "sqlx",
      b: "query! macros verify SQL against the database",
      lo: true,
      q: Q(
        "Why ?1 instead of format!-ing the title in?",
        ["Prevents SQL injection and handles quoting", "Faster to type", "SQLite requires it"],
        "Parameters keep data out of the SQL text.",
      ),
    },
  ]);
  F("A12.3", "unsafe and FFI", [
    {
      ch: "Promise",
      c: "unsafe marks a promise the compiler can't check",
      t: "meaning",
      b: "it disables no checks; it allows five extra operations",
    },
    {
      ch: "FFI",
      c: "Declare C functions in an unsafe extern block",
      t: 'extern "C"',
      b: 'unsafe extern "C" { fn strlen(s: *const c_char) -&gt; usize; }',
    },
    { ch: "Strings", c: "Convert with CString and CStr", t: "C strings", b: "C needs a trailing NUL byte" },
    {
      ch: "Wrap",
      c: "Wrap it in a small safe function",
      t: "safe API",
      b: "callers never write unsafe",
      lo: true,
      q: Q(
        "Why can't a Rust &str go straight to C?",
        ["C expects a NUL-terminated string", "C can't read UTF-8", "It's too long"],
        "CString adds the terminator and checks for interior NULs.",
      ),
    },
  ]);
  F("A12.4", "Rust in the browser with WebAssembly", [
    {
      ch: "WASM",
      c: "Rust compiles to fast, sandboxed WebAssembly",
      t: "target",
      b: "wasm32-unknown-unknown",
    },
    {
      ch: "bindgen",
      c: "wasm-bindgen generates the JavaScript glue",
      t: "#[wasm_bindgen]",
      b: "pub fn greet(name: &amp;str) -&gt; String",
    },
    {
      ch: "Package",
      c: "wasm-pack builds a ready-to-use package",
      t: "build",
      b: "import init, { greet } from './pkg/app.js'",
      lo: true,
      q: Q(
        "What does wasm-bindgen generate?",
        ["JS glue for calling Rust and passing strings", "A server", "Native binaries"],
        "WASM only understands numbers; the glue handles strings and objects.",
      ),
    },
  ]);
  F("A13.1", "CI for a Rust project", [
    {
      ch: "Bar",
      c: "The quality bar",
      t: "checks",
      b: "cargo fmt --check · cargo clippy -- -D warnings · cargo test",
    },
    {
      ch: "Fast first",
      c: "Cache dependencies; let cheap jobs fail first",
      t: "order",
      b: "fmt in seconds, tests in minutes",
    },
    {
      ch: "Matrix",
      c: "Test on each platform and the minimum Rust version",
      t: "MSRV",
      b: "Linux, macOS, Windows · 1.85",
      lo: true,
      q: Q(
        "Why run fmt before the tests?",
        ["It fails in seconds, saving CI time", "Tests need formatted code", "Alphabetical order"],
        "Cheap checks first give the fastest feedback.",
      ),
    },
  ]);
  F("A13.2", "Rust inside Python", [
    {
      ch: "PyO3",
      c: "PyO3 converts types and errors between Rust and Python",
      t: "#[pyfunction]",
      b: "fn count_words(text: &amp;str) -&gt; usize",
    },
    {
      ch: "maturin",
      c: "maturin builds and installs the extension",
      t: "build",
      b: "maturin develop → import fastlib in Python",
    },
    {
      ch: "Design",
      c: "A plain Rust core and a thin wrapper",
      t: "layers",
      b: "test the core with cargo test, the wrapper with pytest",
      lo: true,
      q: Q(
        "Why keep the core free of PyO3 types?",
        ["It stays testable and reusable from Rust", "PyO3 is slow", "maturin requires it"],
        "The wrapper only translates; logic lives in plain Rust.",
      ),
    },
  ]);
  F("A13.3", "The Rust testing toolbox", [
    {
      ch: "proptest",
      c: "Rules for all inputs, with shrinking",
      t: "properties",
      b: "saved regressions re-run every time",
    },
    {
      ch: "insta",
      c: "Snapshot tests: readable diffs of known-good output",
      t: "snapshots",
      b: "cargo insta review to accept changes",
    },
    {
      ch: "Fuzzing",
      c: "Fuzzing finds panics in parsers",
      t: "cargo fuzz",
      b: "random bytes until something breaks",
      lo: true,
      q: Q(
        "Which tool suits checking a big rendered report?",
        ["insta snapshots", "proptest", "fuzzing"],
        "A snapshot shows exactly what changed in the output.",
      ),
    },
  ]);
  F("A13.4", "Flaky tests in Rust", [
    {
      ch: "Shared",
      c: "Tests run in parallel in one process",
      t: "shared state",
      b: "files, environment variables and ports collide",
    },
    {
      ch: "Others",
      c: "Time, randomness, ordering and external services",
      t: "causes",
      b: "the usual suspects",
    },
    {
      ch: "Fixes",
      c: "Unique temp dirs, injected clocks, seeded RNGs, port 0",
      t: "fixes",
      b: "each test owns its resources",
      lo: true,
      q: Q(
        "Two tests set the same environment variable. What happens?",
        ["They can interfere, since they share a process", "Each gets its own copy", "Rust forbids it"],
        "Environment variables are per process, and tests run in parallel threads.",
      ),
    },
  ]);
  F("A13.5", "Rust interview preparation", [
    {
      ch: "Answers",
      c: "Plain words: answer, example, trade-off",
      t: "format",
      b: '"Rc is shared ownership on one thread, e.g. a tree\'s parent links; use Arc across threads."',
    },
    {
      ch: "Errors",
      c: "Read compiler errors aloud",
      t: "method",
      b: "code, spans, the rule, the suggested fixes",
    },
    {
      ch: "Live coding",
      c: "Test cases first, then the simplest working code",
      t: "process",
      b: "say the complexity out loud",
      lo: true,
      q: Q(
        "The compiler says E0502. What's the first thing to say?",
        ["Which borrow conflicts, and where it's used", "Add clone() everywhere", "Use unsafe"],
        "Name the rule and the spans; then choose a fix.",
      ),
    },
  ]);
  F("A14.1", "Cryptography: hash, MAC, AEAD", [
    {
      ch: "Crates",
      c: "RustCrypto (one crate per algorithm) or ring (one curated crate)",
      t: "choice",
      b: "never write your own primitives",
    },
    { ch: "Hash", c: "A hash detects accidental changes", t: "SHA-256", b: "anyone can recompute it" },
    { ch: "HMAC", c: "An HMAC proves who made it", t: "authenticity", b: "needs a secret key" },
    {
      ch: "AEAD",
      c: "AEAD encrypts and authenticates together",
      t: "AES-GCM / ChaCha20-Poly1305",
      b: "never reuse a nonce with the same key",
      lo: true,
      q: Q(
        "An attacker changes a file and its SHA-256. Does a plain hash catch it?",
        ["No; an HMAC would", "Yes", "Only with ring"],
        "Without a secret, anyone can compute a matching hash.",
      ),
    },
  ]);
  F("A14.2", "actix-web, Rocket and Loco", [
    {
      ch: "Same ideas",
      c: "Handlers, extractors and responses",
      t: "shared",
      b: "the concepts carry over from axum",
    },
    {
      ch: "Styles",
      c: "Different styles",
      t: "frameworks",
      b: "actix-web: actors heritage, fast · Rocket: macros and guards · Loco: Rails-like batteries",
    },
    {
      c: "Choose by team, ecosystem and the batteries you need",
      t: "choice",
      b: "axum stays a safe default with Tokio",
      lo: true,
      q: Q(
        "What carries over between these frameworks?",
        ["Handlers, extractors and responses", "Nothing", "Only the HTTP library"],
        "The vocabulary is the same; the style differs.",
      ),
    },
  ]);
  F("A14.3", "Terminal crates", [
    {
      ch: "clap",
      c: "clap derive is the standard (structopt led to it)",
      t: "arguments",
      b: "#[derive(Parser)]",
    },
    { ch: "Colour", c: "Colour only when writing to a terminal", t: "--color", b: "auto · always · never" },
    {
      ch: "TUI",
      c: "crossterm for cross-platform terminal control; ratatui for full-screen apps",
      t: "termion",
      b: "termion is Unix-only",
      lo: true,
      q: Q(
        "Output is piped into a file. Should it contain colour codes?",
        ["No, unless --color=always", "Yes", "Only on Windows"],
        "Escape codes are noise in files and pipes.",
      ),
    },
  ]);
  F("A14.4", "Beyond HTTP: UDP, hyper, QUIC", [
    { ch: "UDP", c: "Datagrams: no guarantees, low overhead", t: "UdpSocket", b: "games, DNS, metrics" },
    { ch: "QUIC", c: "Reliable encrypted streams over UDP", t: "quinn", b: "the transport under HTTP/3" },
    {
      ch: "hyper",
      c: "hyper is the HTTP engine under axum and reqwest",
      t: "layers",
      b: "use it directly only for low-level needs",
      lo: true,
      q: Q(
        "Which protocol may lose or reorder packets?",
        ["UDP", "QUIC", "TCP"],
        "UDP leaves reliability to the application.",
      ),
    },
  ]);
  F("A14.5", "Other async runtimes", [
    {
      ch: "Runtime",
      c: "A runtime polls futures and sleeps until wakers fire",
      t: "job",
      b: "executor + reactor",
    },
    {
      ch: "Choices",
      c: "Tokio is the default; smol is small; async-std is discontinued",
      t: "landscape",
      b: "most libraries assume Tokio",
    },
    {
      ch: "Wasmer",
      c: "Wasmer runs WebAssembly modules from Rust",
      t: "WASM runtime",
      b: "plugins in a sandbox",
      lo: true,
      q: Q(
        "Why does the runtime matter when choosing libraries?",
        ["Many async libraries depend on Tokio", "It doesn't", "Runtimes change syntax"],
        "Mixing runtimes adds threads and compatibility glue.",
      ),
    },
  ]);
  F("A14.6", "Games and graphics", [
    {
      ch: "Bevy",
      c: "Entity–component–system: data in components, logic in systems",
      t: "Bevy",
      b: "built on wgpu",
    },
    { ch: "2D", c: "macroquad and ggez for simple 2D games", t: "small", b: "draw loop, input, sound" },
    {
      ch: "Editors",
      c: "Fyrox for an editor-based workflow; wgpu for raw GPU access",
      t: "range",
      b: "from quick jams to engines",
      lo: true,
      q: Q(
        "In Bevy's ECS, where does game logic live?",
        ["In systems", "In components", "In entities"],
        "Components are plain data; systems run over them.",
      ),
    },
  ]);
  F("A14.7", "Embedded Rust", [
    {
      ch: "Two worlds",
      c: "Raspberry Pi has Linux and std; microcontrollers have neither",
      t: "split",
      b: "rppal on the Pi · no_std + a HAL on a microcontroller",
    },
    {
      ch: "embedded-hal",
      c: "Traits make drivers portable and testable",
      t: "traits",
      b: "a sensor driver works on any chip with an I2C impl",
    },
    {
      ch: "Flash",
      c: "probe-rs flashes and debugs the board",
      t: "tools",
      b: "cargo run → it's on the chip",
      lo: true,
      q: Q(
        "What does no_std give up?",
        ["The standard library's OS parts (heap, files, threads)", "Iterators", "Traits"],
        "core still has iterators, Option, Result and more.",
      ),
    },
  ]);
  F("A14.8", "Desktop apps", [
    {
      ch: "Tauri",
      c: "A web front end with Rust commands, small binaries",
      t: "Tauri",
      b: "#[tauri::command] fn save(…)",
    },
    {
      ch: "Native",
      c: "gtk-rs and relm4 for native GTK; gpui for GPU-drawn apps",
      t: "native",
      b: "integrated look and feel",
    },
    {
      ch: "Pure Rust",
      c: "egui and iced are pure Rust",
      t: "immediate / retained",
      b: "egui redraws every frame; iced uses an Elm-like model",
      lo: true,
      q: Q(
        "Your team knows React. Which fits?",
        ["Tauri", "gtk-rs", "egui"],
        "Tauri reuses web front-end skills.",
      ),
    },
  ]);
  F("A15.1", "Choosing the right collection", [
    {
      ch: "Big-O",
      c: "How work grows with input",
      t: "growth",
      b: "O(1) · O(log n) · O(n) · O(n log n) · O(n²)",
    },
    { ch: "Default", c: "Vec by default", t: "Vec", b: "contiguous memory is fast even when Big-O ties" },
    {
      ch: "Specific",
      c: "Each other collection for a named need",
      t: "map",
      b: "VecDeque queue · HashMap lookup · BTreeMap order · BinaryHeap priority",
      lo: true,
      q: Q(
        "You need keys in sorted order with range queries. Which?",
        ["BTreeMap", "HashMap", "Vec"],
        "BTreeMap keeps keys ordered.",
      ),
    },
  ]);
  CF(
    "A15.2",
    "Linked structures with Option<Box>",
    [
      K("struct") + " Node { val: i32, next: Option&lt;Box&lt;Node&gt;&gt; }",
      K("fn") + " push_front(&amp;" + K("mut self") + ", val: i32) {",
      "    " + K("let") + " old = " + K("self") + ".head.take();",
      "    " + K("self") + ".head = Some(Box::new(Node { val, next: old }));",
      "}",
    ],
    [
      { ch: "Nullable owner", c: "Option<Box<Node>> is a safe, owning, nullable pointer", hi: 0 },
      { ch: "take", c: "take() moves the old head out and leaves None", hi: 2 },
      {
        ch: "Link",
        c: "The new node owns the old list",
        hi: 3,
        q: Q(
          "Why take() instead of using self.head directly?",
          ["You can't move out of a borrowed field", "It's faster", "Box requires it"],
          "take swaps in None, so the move is allowed.",
        ),
      },
      {
        ch: "Graphs",
        c: "Back links and graphs: arenas with indexes",
        t: "beyond lists",
        b: "a Vec of nodes, edges as usize",
      },
    ],
  );
  F("A15.3", "SQL from Rust, safely", [
    {
      ch: "Parameters",
      c: "Values are parameters; identifiers need an allow-list",
      t: "injection",
      b: "ORDER BY must come from a fixed list, not user text",
    },
    {
      ch: "Transactions",
      c: "All or nothing; Rust's roll back on drop",
      t: "sqlx",
      b: "let tx = pool.begin().await?; … tx.commit().await?",
    },
    {
      ch: "Queries",
      c: "JOIN, GROUP BY and indexes",
      t: "SQL",
      b: "EXPLAIN shows whether an index is used",
      lo: true,
      q: Q(
        "A function returns early with ? before commit. What happens to the transaction?",
        ["It rolls back when dropped", "It commits", "It stays open"],
        "Dropping an uncommitted transaction rolls it back.",
      ),
    },
  ]);
  F("A15.4", "Config, logging and tracing", [
    {
      ch: "Config",
      c: "From the environment, validated into types at start-up",
      t: "fail fast",
      b: "a bad PORT stops the program with a clear message",
    },
    {
      ch: "Facades",
      c: "log is the facade; tracing adds fields and spans",
      t: "events",
      b: 'info!(order_id, "paid")',
    },
    {
      ch: "Levels",
      c: "RUST_LOG sets levels without recompiling",
      t: "env",
      b: "RUST_LOG=myapp=debug,hyper=warn",
      lo: true,
      q: Q(
        "How do you see debug logs for only your crate?",
        ["RUST_LOG=myapp=debug", "Recompile", "Edit every info!"],
        "The filter is read at start-up.",
      ),
    },
  ]);
  F("A15.5", "Shipping Rust", [
    {
      ch: "Docker",
      c: "Multi-stage builds ship only the binary",
      t: "image",
      b: "build in rust:1, copy into a slim runtime image",
    },
    {
      ch: "CI",
      c: "fmt, clippy, tests and audits on every pull request",
      t: "pipeline",
      b: "cargo audit for known vulnerabilities",
    },
    {
      ch: "Releases",
      c: "Conventional commits drive SemVer and changelogs",
      t: "release",
      b: "feat → minor, fix → patch",
      lo: true,
      q: Q(
        "Why multi-stage builds?",
        ["The final image has no compiler: small and safer", "Faster compiles", "Docker requires it"],
        "Only the binary and its runtime needs ship.",
      ),
    },
  ]);
  F("A15.6", "System design: rough numbers first", [
    {
      ch: "Scale out",
      c: "Stateless servers scale out; plan for the database",
      t: "app tier",
      b: "the database is the bottleneck",
    },
    {
      ch: "Estimate",
      c: "Requests per second, data size, latency",
      t: "numbers",
      b: "1 M requests a day ≈ 12 per second on average",
    },
    {
      ch: "Cache",
      c: "Caches trade freshness for speed; queues smooth bursts",
      t: "tools",
      b: "measure before adding either",
      lo: true,
      q: Q(
        "Peak traffic is often several times the average. Design for…",
        ["The peak", "The average", "The minimum"],
        "Systems fail at the peaks.",
      ),
    },
  ]);

  /* ---------------- portfolio projects */
  F("Q1.1", "Plan the load tester", [
    {
      ch: "Measure",
      c: "Throughput, latency percentiles, statuses and errors",
      t: "metrics",
      b: "p50, p95, p99: averages hide slow requests",
    },
    {
      ch: "Validate",
      c: "Validate the plan before sending anything",
      t: "safety",
      b: "a typo shouldn't send a million requests",
    },
    {
      ch: "Target",
      c: "A Target trait separates the core from HTTP",
      t: "design",
      b: "tests use a fake target",
      lo: true,
      q: Q(
        "Why p99 and not just the average?",
        ["The slowest 1% can be terrible while the average looks fine", "It is easier", "Averages are wrong"],
        "Users notice tail latency.",
      ),
    },
  ]);
  F("Q1.2", "Build the core", [
    {
      ch: "Semaphore",
      c: "A Semaphore caps requests in flight",
      t: "concurrency",
      b: "50 permits = at most 50 at once",
    },
    { ch: "JoinSet", c: "JoinSet collects outcomes", t: "results", b: "status, duration, error" },
    {
      ch: "Timing",
      c: "Time each request and the whole run",
      t: "timers",
      b: "Instant::now() before and after",
    },
    {
      ch: "Percentiles",
      c: "Nearest-rank percentiles from sorted durations",
      t: "p95",
      b: "sorted[ceil(0.95 × n) - 1]",
      lo: true,
      q: Q(
        "100 durations, sorted. Which index is p95 by nearest rank?",
        ["94", "95", "99"],
        "ceil(0.95 × 100) = 95, minus one for zero-based indexing.",
      ),
    },
  ]);
  F("Q1.3", "Ship the load tester", [
    { ch: "Reports", c: "Human and JSON reports from one struct", t: "output", b: "--json for scripts" },
    {
      ch: "Exit codes",
      c: "Exit codes make it a CI gate",
      t: "gate",
      b: "non-zero when p95 exceeds the budget",
    },
    {
      ch: "Release",
      c: "Tagged releases publish binaries",
      t: "CI",
      b: "fmt, clippy and tests on every change",
      lo: true,
      q: Q(
        "How does CI know a load test failed?",
        ["A non-zero exit code", "It reads the report", "It can't"],
        "Exit codes are the contract with automation.",
      ),
    },
  ]);
  F("Q2.1", "Plan the flaky-test analyser", [
    {
      ch: "Input",
      c: "JUnit XML is the common test-result format",
      t: "data",
      b: "many runs of the same suite",
    },
    {
      ch: "Flaky",
      c: "Passed and failed on the same code",
      t: "definition",
      b: "flips between runs reveal the pattern",
    },
    {
      ch: "Ids",
      c: "Stable test ids make runs comparable",
      t: "identity",
      b: "suite + class + name",
      lo: true,
      q: Q(
        "A test failed after a code change. Is it flaky?",
        ["Not necessarily: the code changed", "Yes", "Always"],
        "Flaky means different results on the same code.",
      ),
    },
  ]);
  F("Q2.2", "Parse and analyse", [
    {
      ch: "Parse",
      c: "roxmltree parses XML into a queryable tree",
      t: "parser",
      b: "with descriptive errors",
    },
    {
      ch: "Lenient",
      c: "Be lenient with real-world variations, and test each one",
      t: "robust",
      b: "missing time attributes, nested suites",
    },
    {
      ch: "Aggregate",
      c: "Aggregate results per test across runs",
      t: "analysis",
      b: "pass rate, flip count, last failure",
      lo: true,
      q: Q(
        "A test passed 9 times and failed once on the same commit. Flip count?",
        ["At least 1, likely 2", "0", "10"],
        "Each change between pass and fail is a flip.",
      ),
    },
  ]);
  F("Q2.3", "Ship the analyser", [
    { ch: "Gate", c: "Exit codes turn it into a CI quality gate", t: "CI", b: "fail on new flaky tests" },
    {
      ch: "Allow-list",
      c: "Known, owned problems go in an allow-list",
      t: "triage",
      b: "new problems stand out",
    },
    {
      ch: "Report",
      c: "Lead with what to do",
      t: "report",
      b: "the worst offenders first, with owners",
      lo: true,
      q: Q(
        "Why an allow-list?",
        ["To separate new problems from known ones", "To hide failures", "Speed"],
        "A gate that always fails gets ignored.",
      ),
    },
  ]);
  F("Q3.1", "Plan the intrusion detector", [
    { ch: "Format", c: "One log format, parsed well", t: "scope", b: "beats many formats parsed loosely" },
    { ch: "Rule", c: "N failures within a W-second window per IP", t: "rule", b: "5 failures in 60 s" },
    {
      ch: "Bursts",
      c: "Alert once per burst, then rearm",
      t: "noise",
      b: "no alert storms",
      lo: true,
      q: Q(
        "Why alert once per burst?",
        ["One attack shouldn't produce hundreds of alerts", "To save memory", "Logs require it"],
        "Alert fatigue makes people ignore alerts.",
      ),
    },
  ]);
  F("Q3.2", "Parser and sliding window", [
    {
      ch: "Regex",
      c: "A compiled regex turns lines into events",
      t: "parse",
      b: "non-matching lines are ignored",
    },
    {
      ch: "Window",
      c: "A per-IP VecDeque is the sliding window",
      t: "O(1)",
      b: "pop old timestamps from the front, push the new one",
    },
    {
      ch: "Alert",
      c: "When the deque holds N events, alert",
      t: "threshold",
      b: "len() &gt;= 5",
      lo: true,
      q: Q(
        "Why compile the regex once?",
        ["Compiling per line would be slow", "Regexes can only compile once", "Style"],
        "Build it once (e.g. LazyLock) and reuse it.",
      ),
    },
  ]);
  F("Q3.3", "Ship the detector", [
    {
      ch: "Follow",
      c: "Follow files like tail -f",
      t: "robust",
      b: "partial lines, truncation and rotation",
    },
    {
      ch: "Output",
      c: "Alerts as JSON lines; webhooks sent asynchronously",
      t: "alerts",
      b: "a slow webhook never blocks reading",
    },
    {
      ch: "Bench",
      c: "Benchmark lines per second",
      t: "proof",
      b: "numbers for the README",
      lo: true,
      q: Q(
        "Why send webhooks asynchronously?",
        ["A slow endpoint mustn't stall log reading", "Webhooks require it", "It's shorter"],
        "Reading must keep up with the log.",
      ),
    },
  ]);
  F("W1.1", "Plan the API", [
    {
      ch: "Contract",
      c: "A written contract first",
      t: "contract",
      b: "routes, shapes, status codes and errors",
    },
    {
      ch: "Pages",
      c: "Paginate with defaults, caps and a total count",
      t: "paging",
      b: "?page=2&amp;per_page=20 (max 100)",
    },
    {
      ch: "Layers",
      c: "Routes, service and repository",
      t: "design",
      b: "each layer testable on its own",
      lo: true,
      q: Q(
        "Why cap per_page?",
        ["So one request can't ask for a million rows", "Style", "JSON limit"],
        "Caps protect the server from expensive requests.",
      ),
    },
  ]);
  F("W1.2", "Repository and handlers", [
    {
      ch: "Connection",
      c: "Arc<Mutex<Connection>> is a simple, correct start for SQLite",
      t: "state",
      b: "shared by every handler",
    },
    {
      ch: "Rows",
      c: "One row mapper; LIMIT/OFFSET and COUNT for pages",
      t: "queries",
      b: "parameters always",
    },
    {
      ch: "PATCH",
      c: "PATCH with Option fields updates only what was sent",
      t: "partial update",
      b: "None means 'leave unchanged'",
      lo: true,
      q: Q(
        "A PATCH body only has title. What happens to body?",
        ["It stays unchanged", "It becomes empty", "Error"],
        "Missing fields are None and skipped.",
      ),
    },
  ]);
  F("W1.3", "Ship the API", [
    {
      ch: "Config",
      c: "Typed configuration from env vars, validated at start-up",
      t: "config",
      b: "fails fast",
    },
    {
      ch: "Logs",
      c: "TraceLayer logs every request through tracing",
      t: "observability",
      b: "method, path, status, latency",
    },
    {
      ch: "Shutdown",
      c: "Graceful shutdown finishes requests in flight",
      t: "deploys",
      b: "no dropped requests on restart",
      lo: true,
      q: Q(
        "What does graceful shutdown do with requests in progress?",
        ["Lets them finish", "Drops them", "Restarts them"],
        "It stops accepting new work and waits for current work.",
      ),
    },
  ]);
  F("W2.1", "Plan the storage engine", [
    {
      ch: "Log",
      c: "An append-only log plus an in-memory index",
      t: "design",
      b: "writes append; the index maps key → position",
    },
    {
      ch: "Tombstones",
      c: "Removals are recorded, not erased",
      t: "delete",
      b: "compaction reclaims the space later",
    },
    {
      ch: "Integrity",
      c: "Checksums and lengths detect torn writes",
      t: "safety",
      b: "a half-written last record is ignored",
      lo: true,
      q: Q(
        "Why append instead of updating in place?",
        ["Sequential writes are fast and crash-safe", "Files can't be edited", "Less memory"],
        "A crash can't corrupt old records.",
      ),
    },
  ]);
  F("W2.2", "Build the engine", [
    {
      ch: "Open",
      c: "Opening replays the log into an index of positions",
      t: "start-up",
      b: "the last write for a key wins",
    },
    { ch: "Set/remove", c: "Set and remove append records", t: "writes", b: "a remove appends a tombstone" },
    { ch: "Get", c: "Get reads one value from disk", t: "reads", b: "seek to the indexed position" },
    {
      ch: "Compact",
      c: "Compaction rewrites only live data",
      t: "space",
      b: "then swaps files atomically",
      lo: true,
      q: Q(
        "Why swap compacted files atomically?",
        ["A crash mid-compaction leaves a valid file", "It's faster", "Style"],
        "Rename is atomic, so there's never a half-written database.",
      ),
    },
  ]);
  F("W2.3", "Ship the engine", [
    {
      ch: "CLI",
      c: "A clap CLI with stdout/stderr discipline and exit codes",
      t: "kvs",
      b: "kvs set k v · kvs get k",
    },
    { ch: "stats", c: "stats exposes health", t: "visibility", b: "live keys, dead bytes, compaction count" },
    {
      ch: "Bench",
      c: "criterion measures the cost of durability",
      t: "numbers",
      b: "with and without fsync",
      lo: true,
      q: Q(
        "What does fsync buy?",
        ["Data survives a power loss", "Faster writes", "Smaller files"],
        "It forces data to the disk, at a cost criterion can show.",
      ),
    },
  ]);
  F("W3.1", "Plan the Game of Life", [
    {
      ch: "Rules",
      c: "Three rules make the whole game",
      t: "rules",
      b: "2 or 3 neighbours: live on · exactly 3: born · otherwise: dies",
    },
    {
      ch: "Buffer",
      c: "A flat buffer is fast and shareable with JavaScript",
      t: "memory",
      b: "index = row × width + column",
    },
    {
      ch: "Edges",
      c: "Wrap around with modular arithmetic",
      t: "torus",
      b: "(row + height - 1) % height",
      lo: true,
      q: Q(
        "A live cell with 4 neighbours…",
        ["Dies", "Lives", "Is born"],
        "More than 3 neighbours is overcrowding.",
      ),
    },
  ]);
  F("W3.2", "Build the universe", [
    {
      ch: "Two buffers",
      c: "Compute the next generation into a second buffer, then swap",
      t: "double buffer",
      b: "every cell reads the old state",
    },
    {
      ch: "Interact",
      c: "Toggle cells and insert patterns",
      t: "RLE",
      b: "a glider from a run-length encoded string",
    },
    {
      ch: "Test",
      c: "Known patterns are the tests",
      t: "patterns",
      b: "still lifes stay, oscillators repeat",
      lo: true,
      q: Q(
        "Why a second buffer?",
        ["Updating in place would mix old and new states", "Speed only", "WASM needs two"],
        "All cells must change based on the same generation.",
      ),
    },
  ]);
  F("W3.3", "Ship it to the web", [
    { ch: "Build", c: "wasm-pack builds a ready-to-serve package", t: "wasm-pack", b: "no bundler needed" },
    {
      ch: "Size",
      c: "Size settings and wasm-opt shrink the module",
      t: "optimise",
      b: 'opt-level = "z", lto = true',
    },
    {
      ch: "Deploy",
      c: "GitHub Actions publish it to Pages",
      t: "CI",
      b: "a live demo link for the README",
      lo: true,
      q: Q(
        "What does wasm-opt do?",
        ["Shrinks and speeds up the .wasm file", "Adds JavaScript", "Compiles Rust"],
        "It optimises the compiled WebAssembly further.",
      ),
    },
  ]);
})();
