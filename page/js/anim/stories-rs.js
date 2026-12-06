/* Rust course: story animations for the lessons without a hand-drawn one (see story.js). */
(function () {
  var K = function (s) {
    return '<span class="k">' + s + "</span>";
  };
  var Cm = function (s) {
    return '<span class="c">' + s + "</span>";
  };
  var L = function (s) {
    return '<span class="lo">' + s + "</span>";
  };
  var C = function (s) {
    return "<code>" + s + "</code>";
  };
  var S = ANIM.story;
  S("1.1", {
    title: "One installer, three tools",
    actors: {
      ru: { k: "box", x: 280, y: 60, w: 240, html: "<small>installer</small>rustup" },
      a1: { k: "arrow", x: 330, y: 160, x2: 170, y2: 270 },
      a2: { k: "arrow", x: 400, y: 160, x2: 400, y2: 270 },
      a3: { k: "arrow", x: 470, y: 160, x2: 630, y2: 270 },
      rc: { k: "box", x: 60, y: 280, w: 220, html: "<small>compiler</small>rustc" },
      cg: { k: "box", x: 300, y: 280, w: 200, html: "<small>build tool</small>cargo" },
      sd: { k: "box", x: 520, y: 280, w: 240, html: "<small>library + docs</small>std" },
      up: {
        k: "text",
        x: 60,
        y: 440,
        w: 700,
        html: C("rustup update") + " brings all three to the newest stable release (every six weeks)",
      },
      v: {
        k: "text",
        x: 60,
        y: 560,
        w: 700,
        html: C("rustc --version") + " and " + C("cargo --version") + " check what you have",
      },
    },
    steps: [
      { c: "<code>rustup</code> installs and manages your Rust toolchain", s: { ru: { o: 1 } } },
      {
        ch: "The tools",
        c: "It installs the compiler, Cargo and the standard library together",
        s: { a1: { o: 1 }, a2: { o: 1 }, a3: { o: 1 }, rc: { o: 1 }, cg: { o: 1 }, sd: { o: 1 } },
      },
      {
        ch: "Updating",
        c: "One command keeps them all up to date",
        q: [
          "How often does a new stable Rust come out?",
          ["Every six weeks", "Once a year", "Every day"],
          0,
          "Stable releases follow a six-week train; editions bundle bigger changes every few years.",
        ],
        s: { up: { o: 1 } },
      },
      { c: "Check your versions any time", s: { v: { o: 1 } } },
    ],
  });

  S("1.2", {
    title: "From main.rs to a program you can run",
    actors: {
      code: {
        k: "code",
        x: 40,
        y: 30,
        lines: [K("fn") + " main() {", '    println!("Hello, {}!", "world");', "}"],
        w: 620,
      },
      m: { k: "lbl", x: 60, y: 200, html: "fn main: the program starts here" },
      c: { k: "box", x: 60, y: 260, html: "rustc main.rs" },
      ar: { k: "arrow", x: 300, y: 300, x2: 400, y2: 300 },
      exe: { k: "box", x: 410, y: 260, html: "<small>native program</small>./main", cls: "lo" },
      out: { k: "out", x: 60, y: 420, html: "" },
      ph: {
        k: "text",
        x: 60,
        y: 520,
        w: 700,
        html:
          C("{}") +
          " is a gap filled by the next argument. The ! means println! is a macro, checked at compile time.",
      },
    },
    steps: [
      { c: "Every program starts at <code>fn main</code>", s: { code: { o: 1, hi: 0 }, m: { o: 1 } } },
      {
        ch: "Compile",
        c: "<code>rustc</code> turns the source into a program that runs on its own",
        s: { c: { o: 1 }, ar: { o: 1 }, exe: { o: 1 } },
      },
      {
        ch: "Run",
        c: 'Running it fills the <code>{}</code> with "world"',
        q: [
          "What does it print?",
          ["Hello, world!", "Hello, {}!", 'Hello, "world"!'],
          0,
          "{} is replaced by the value given after the format string.",
        ],
        s: { code: { hi: 1 }, out: { o: 1, html: "Hello, world!" } },
      },
      { c: "A mismatch between gaps and values won't even compile", s: { ph: { o: 1 } } },
    ],
  });

  S("1.3", {
    title: "What cargo new sets up, and the commands you use",
    actors: {
      t: {
        k: "text",
        x: 60,
        y: 40,
        w: 700,
        html:
          C("hello_cargo/") +
          "<br>&nbsp;&nbsp;" +
          C("Cargo.toml") +
          "<br>&nbsp;&nbsp;" +
          C("src/main.rs") +
          "<br>&nbsp;&nbsp;" +
          C(".git/"),
        size: 28,
      },
      ck: { k: "box", x: 60, y: 280, w: 220, html: "<small>fast check</small>cargo check" },
      rn: { k: "box", x: 300, y: 280, w: 200, html: "<small>build + run</small>cargo run" },
      rl: { k: "box", x: 520, y: 280, w: 240, html: "<small>optimised</small>build --release", cls: "lo" },
      tg: {
        k: "text",
        x: 60,
        y: 440,
        w: 700,
        html: "Programs land in " + C("target/debug/") + " or " + C("target/release/"),
      },
      lk: {
        k: "text",
        x: 60,
        y: 560,
        w: 700,
        html: C("Cargo.lock") + " records exact dependency versions so builds repeat",
      },
    },
    steps: [
      {
        c: "<code>cargo new</code> makes a package: Cargo.toml, src/main.rs and a git repository",
        s: { t: { o: 1 } },
      },
      {
        ch: "Commands",
        c: "<code>check</code> only verifies; <code>run</code> builds and runs; <code>--release</code> builds a fast program",
        s: { ck: { o: 1 }, rn: { o: 1 }, rl: { o: 1 } },
      },
      {
        c: "Each kind of build has its own folder",
        q: [
          "Where does <code>cargo build --release</code> put the program?",
          ["target/release/", "target/debug/", "src/"],
          0,
          "Debug and release builds live side by side under target/.",
        ],
        s: { tg: { o: 1 } },
      },
      { c: "Cargo.lock pins versions", s: { lk: { o: 1 } } },
    ],
  });

  S("2.1", {
    title: "read_line borrows your String to fill it",
    actors: {
      code: {
        k: "code",
        x: 40,
        y: 30,
        lines: [
          K("let mut") + " guess = String::new();",
          "io::stdin()",
          "    .read_line(&" + K("mut") + " guess)",
          '    .expect("Failed to read line");',
        ],
        size: 25,
      },
      t: { k: "name", x: 60, y: 300, html: "guess" },
      v: { k: "val", x: 200, y: 280, html: '""', w: 220, h: 80 },
      b: { k: "arrow", x: 640, y: 120, x2: 430, y2: 310 },
      bl: { k: "lbl", x: 470, y: 230, html: "&mut: lent to change" },
      typed: { k: "chip", x: 470, y: 420, html: "42 ⏎" },
      r: {
        k: "text",
        x: 60,
        y: 520,
        w: 700,
        html: "<code>read_line</code> returns a Result: <code>expect</code> stops the program with your message if reading failed",
      },
    },
    steps: [
      {
        c: "An empty String, marked <code>mut</code> because it will change",
        s: { code: { o: 1, hi: 0 }, t: { o: 1 }, v: { o: 1 } },
      },
      {
        ch: "&mut",
        c: "<code>&mut guess</code> lends the String to read_line, which may change it",
        s: { code: { hi: 2 }, b: { o: 1 }, bl: { o: 1 } },
      },
      { c: "The player types 42 and presses Enter", s: { typed: { o: 1 } } },
      {
        c: "The line is added to the String, newline included",
        q: [
          "What does <code>guess</code> hold now?",
          ['"42\\n"', '"42"', "42"],
          0,
          "read_line keeps the newline from Enter; trim() removes it later.",
        ],
        s: { typed: { o: 0, x: 220, y: 290 }, v: { html: '"42\\n"' } },
      },
      { ch: "Result", c: "Reading can fail, so it returns a Result", s: { code: { hi: 3 }, r: { o: 1 } } },
    ],
  });

  S("2.2", {
    title: "A crate from crates.io",
    actors: {
      toml: { k: "code", x: 40, y: 30, lines: ["[dependencies]", "rand = " + L('"0.9"')], size: 26, w: 400 },
      io: { k: "box", x: 480, y: 40, html: "<small>crates.io</small>rand 0.9.2" },
      ar: { k: "arrow", x: 470, y: 90, x2: 410, y2: 90 },
      sv: { k: "text", x: 60, y: 260, w: 700, html: C('"0.9"') + " means: any 0.9.x version, never 0.10" },
      lk: {
        k: "text",
        x: 60,
        y: 340,
        w: 700,
        html: C("Cargo.lock") + " remembers the exact one chosen: 0.9.2",
      },
      code: {
        k: "code",
        x: 40,
        y: 450,
        lines: [K("let") + " secret = rand::random_range(1..=100);"],
        size: 25,
      },
      rg: {
        k: "text",
        x: 60,
        y: 580,
        w: 700,
        html: C("1..=100") + " includes 100; " + C("1..100") + " would stop at 99",
      },
    },
    steps: [
      { c: "Declare the crate in Cargo.toml", s: { toml: { o: 1, hi: 1 } } },
      { ch: "Download", c: "The next build fetches it from crates.io", s: { io: { o: 1 }, ar: { o: 1 } } },
      { ch: "Versions", c: "The version is a range of compatible releases…", s: { sv: { o: 1 } } },
      { c: "…and Cargo.lock pins the exact one, so every build is the same", s: { lk: { o: 1 } } },
      {
        ch: "Ranges",
        c: "Use it: a random number from 1 to 100",
        q: [
          "Can <code>random_range(1..=100)</code> give 100?",
          ["Yes", "No", "Only rarely in release builds"],
          0,
          "..= is inclusive, so 100 is in the range.",
        ],
        s: { code: { o: 1, hi: 0 }, rg: { o: 1 } },
      },
    ],
  });

  S("2.3", {
    title: "Turning bad input into another try",
    actors: {
      code: {
        k: "code",
        x: 40,
        y: 30,
        lines: [
          K("let") + " guess: u32 = " + K("match") + " guess.trim().parse() {",
          "    Ok(num) => num,",
          "    Err(_) => " + K("continue") + ",",
          "};",
        ],
        size: 24,
      },
      in1: { k: "chip", x: 60, y: 280, html: '"42\\n"' },
      t1: { k: "chip", x: 300, y: 280, html: '"42"' },
      ok: { k: "box", x: 520, y: 276, html: "Ok(42)" },
      in2: { k: "chip", x: 60, y: 420, html: '"abc\\n"' },
      er: { k: "box", x: 520, y: 416, html: "Err(…)", cls: "lo" },
      cn: {
        k: "text",
        x: 60,
        y: 540,
        w: 700,
        html: "<code>continue</code> goes back to the top of the loop and asks again; no crash",
      },
      tl: { k: "lbl", x: 300, y: 250, html: "trim" },
    },
    steps: [
      {
        c: "<code>parse</code> returns a Result; the <code>u32</code> annotation says what to parse into",
        s: { code: { o: 1, hi: 0 } },
      },
      {
        ch: "A number",
        c: '<code>"42\\n"</code> is trimmed, then parsed: Ok(42)',
        s: { in1: { o: 1 }, t1: { o: 1 }, tl: { o: 1 }, ok: { o: 1 } },
      },
      { c: "The <code>Ok</code> arm hands the number to <code>guess</code>", s: { code: { hi: 1 } } },
      {
        ch: "Not a number",
        c: '"abc" can\'t be parsed: Err',
        q: [
          'Which arm runs for "abc"?',
          ["Err(_) => continue", "Ok(num) => num", "Neither: it panics"],
          0,
          "parse returns Err, and match picks the Err arm.",
        ],
        s: { in2: { o: 1 }, er: { o: 1 } },
      },
      {
        c: "The <code>Err</code> arm starts the next pass of the loop",
        s: { code: { hi: 2 }, cn: { o: 1 } },
      },
    ],
  });

  S("3.1", {
    title: "mut, constants and shadowing",
    actors: {
      code: {
        k: "code",
        x: 40,
        y: 30,
        lines: [
          K("const") + " MAX: u32 = 100;",
          K("let") + " x = 5;",
          "x = 6;",
          K("let") + ' spaces = "   ";',
          K("let") + " spaces = spaces.len();",
        ],
        size: 25,
      },
      c: { k: "box", x: 60, y: 300, html: "<small>const, compile time</small>MAX = 100" },
      xt: { k: "name", x: 380, y: 310, html: "x" },
      xv: { k: "val", x: 450, y: 290, html: "5", w: 100, h: 76 },
      st: { k: "stamp", x: 380, y: 400, html: "error: cannot assign twice" },
      fx: { k: "text", x: 380, y: 450, html: "fix: " + C("let mut x = 5;") },
      s1: { k: "box", x: 60, y: 540, html: '<small>spaces: &amp;str</small>"   "' },
      s2: { k: "box", x: 320, y: 540, html: "<small>spaces: usize</small>3", cls: "lo" },
      sl: { k: "lbl", x: 580, y: 560, html: "new type" },
    },
    steps: [
      {
        ch: "const",
        c: "A constant is typed, named in capitals and known at compile time",
        s: { code: { o: 1, hi: 0 }, c: { o: 1 } },
      },
      {
        ch: "Immutable",
        c: "Variables can't change unless you say <code>mut</code>",
        s: { code: { hi: 1 }, xt: { o: 1 }, xv: { o: 1 } },
      },
      {
        c: "So assigning again is a compile error",
        q: [
          "Does <code>x = 6;</code> compile after <code>let x = 5;</code>?",
          ["No", "Yes", "Only in release builds"],
          0,
          "x isn't mut, so the compiler refuses the second assignment.",
        ],
        s: { code: { hi: 2 }, st: { o: 1 }, fx: { o: 1 } },
      },
      {
        ch: "Shadowing",
        c: "<code>let</code> again makes a <b>new</b> variable with the same name, even of a new type",
        s: { code: { hi: 4 }, s1: { o: 1 }, s2: { o: 1 }, sl: { o: 1 } },
      },
    ],
  });

  S("3.3", {
    title: "Tuples group, arrays repeat",
    actors: {
      code: {
        k: "code",
        x: 40,
        y: 30,
        lines: [
          K("let") + " tup: (i32, f64, char) = (500, 6.4, 'x');",
          K("let") + " (a, b, c) = tup;",
          K("let") + ' days = ["Mon", "Tue", "Wed"];',
          "days[5]",
        ],
        size: 23,
      },
      t: { k: "row", x: 80, y: 260, cells: ["500", "6.4", "'x'"] },
      tl: { k: "lbl", x: 400, y: 282, html: "different types, fixed size" },
      av: { k: "text", x: 80, y: 360, html: C("a = 500") + " &nbsp; " + C("tup.1 = 6.4") },
      d: { k: "row", x: 80, y: 460, cells: ["Mon", "Tue", "Wed"] },
      dl: { k: "lbl", x: 400, y: 482, html: "one type, fixed length" },
      st: { k: "stamp", x: 80, y: 600, html: "panic: index out of bounds: the len is 3 but the index is 5" },
    },
    steps: [
      {
        ch: "Tuples",
        c: "A tuple holds a fixed set of values of different types",
        s: { code: { o: 1, hi: 0 }, t: { o: 1 }, tl: { o: 1 } },
      },
      {
        c: "Destructure it, or use <code>.0</code>, <code>.1</code>, <code>.2</code>",
        s: { code: { hi: 1 }, av: { o: 1 } },
      },
      {
        ch: "Arrays",
        c: "An array holds a fixed number of values of one type",
        s: { code: { hi: 2 }, d: { o: 1 }, dl: { o: 1 } },
      },
      {
        ch: "Bounds",
        c: "Indexing past the end is caught at run time with a panic",
        q: [
          "What happens with <code>days[5]</code>?",
          ["A panic", "Garbage memory", '""'],
          0,
          "Rust checks every index, so it stops instead of reading memory it doesn't own.",
        ],
        s: { code: { hi: 3 }, st: { o: 1 } },
      },
    ],
  });

  S("3.4", {
    title: "The last expression is the return value",
    actors: {
      code: {
        k: "code",
        x: 40,
        y: 30,
        lines: [K("fn") + " plus_one(x: i32) -> i32 {", "    x + 1", "}", K("let") + " y = plus_one(5);"],
      },
      tp: { k: "lbl", x: 60, y: 260, html: "typed parameter and return type" },
      in: { k: "chip", x: 60, y: 320, html: "5" },
      box: { k: "box", x: 200, y: 316, html: "x + 1" },
      out: { k: "chip", x: 420, y: 320, html: "6", cls: "lo" },
      semi: {
        k: "text",
        x: 60,
        y: 450,
        w: 700,
        html:
          "With a semicolon, " +
          C("x + 1;") +
          " becomes a statement: the function returns <code>()</code> and the compiler complains",
      },
      st: { k: "stamp", x: 60, y: 580, html: "error: mismatched types: expected i32, found ()" },
    },
    steps: [
      { c: "Parameters and the return type are written out", s: { code: { o: 1, hi: 0 }, tp: { o: 1 } } },
      {
        ch: "Expression",
        c: "<code>x + 1</code> has no semicolon: it is the value the function gives back",
        s: { code: { hi: 1 }, in: { o: 1 }, box: { o: 1 } },
      },
      { c: "So <code>plus_one(5)</code> is 6", s: { code: { hi: 3 }, out: { o: 1 } } },
      {
        ch: "The semicolon",
        c: "A semicolon turns the expression into a statement",
        q: [
          "What does <code>fn f() -> i32 { 5; }</code> do?",
          ["Fails to compile", "Returns 5", "Returns 0"],
          0,
          "5; is a statement, so the body produces (), not an i32.",
        ],
        s: { semi: { o: 1 }, st: { o: 1 } },
      },
    ],
  });

  S("3.5", {
    title: "if is an expression; loop can return a value",
    actors: {
      code: {
        k: "code",
        x: 40,
        y: 30,
        lines: [
          K("let") + " size = " + K("if") + ' n > 10 { "big" } ' + K("else") + ' { "small" };',
          K("let mut") + " c = 0;",
          K("let") +
            " r = " +
            K("loop") +
            " { c += 1; " +
            K("if") +
            " c == 3 { " +
            K("break") +
            " c * 10; } };",
        ],
        size: 22,
      },
      n: { k: "chip", x: 60, y: 260, html: "n = 4" },
      s: { k: "val", x: 260, y: 250, html: '"small"', w: 200, h: 80 },
      cn: { k: "row", x: 60, y: 420, cells: ["1", "2", "3"] },
      cl: { k: "lbl", x: 300, y: 442, html: "c each pass" },
      r: { k: "val", x: 60, y: 540, html: "30", w: 120, h: 80 },
      rl: { k: "text", x: 210, y: 556, html: C("break c * 10") + " hands 30 to r" },
    },
    steps: [
      {
        ch: "if",
        c: "<code>if</code> produces a value, so it can go on the right of <code>let</code>",
        s: { code: { o: 1, hi: 0 }, n: { o: 1 } },
      },
      { c: "n is 4, so the else block's value is chosen", s: { s: { o: 1 } } },
      {
        ch: "loop",
        c: "<code>loop</code> repeats until <code>break</code>",
        s: { code: { hi: 2 }, cn: { o: 1, hot: 0 } },
      },
      { c: "…c counts up…", d: 2.5, s: { cn: { hot: 1 } } },
      {
        c: "When c is 3, <code>break</code> leaves the loop with a value",
        q: [
          "What is <code>r</code>?",
          ["30", "3", "()"],
          0,
          "break c * 10 ends the loop and makes 30 the loop's value.",
        ],
        s: { cn: { hot: 2 }, r: { o: 1 }, rl: { o: 1 } },
      },
    ],
  });

  S("4.2", {
    title: "Passing a value moves it; returning gives it back",
    actors: {
      code: {
        k: "code",
        x: 40,
        y: 30,
        lines: [
          K("let") + ' s = String::from("hi");',
          "takes(s);",
          Cm('// println!("{s}"); would not compile'),
          K("let") + " s2 = gives();",
        ],
        size: 25,
      },
      mt: { k: "lbl", x: 60, y: 260, html: "main" },
      ft: { k: "lbl", x: 440, y: 230, html: "inside takes" },
      st: { k: "name", x: 60, y: 310, html: "s" },
      sv: { k: "val", x: 160, y: 290, html: '"hi"', w: 160, h: 80 },
      pt: { k: "name", x: 440, y: 260, html: "param", cls: "b" },
      gone: { k: "text", x: 60, y: 400, w: 340, html: "s is moved: no longer usable" },
      dr: { k: "lbl", x: 460, y: 400, html: "dropped when takes ends" },
      g: { k: "name", x: 60, y: 520, html: "s2" },
      gv: { k: "val", x: 160, y: 500, html: '"new"', w: 160, h: 80 },
      gl: { k: "text", x: 360, y: 520, w: 400, html: "returned: ownership moves to the caller" },
    },
    steps: [
      {
        c: "<code>s</code> owns a String",
        s: { code: { o: 1, hi: 0 }, mt: { o: 1 }, st: { o: 1 }, sv: { o: 1 } },
      },
      {
        ch: "Move in",
        c: "Passing it to a function moves it, just like assignment",
        s: {
          code: { hi: 1 },
          ft: { o: 1 },
          pt: { o: 1 },
          sv: { x: 600 },
          st: { cls: "", o: 0.35 },
          gone: { o: 1 },
        },
      },
      {
        c: "When the function ends, its parameter goes out of scope and the String is freed",
        q: [
          "Can main print <code>s</code> after <code>takes(s)</code>?",
          ["No", "Yes", "Only once"],
          0,
          "Ownership moved into takes, and the String was dropped there.",
        ],
        s: { code: { hi: 2 }, sv: { o: 0 }, pt: { o: 0.35 }, dr: { o: 1 } },
      },
      {
        ch: "Move out",
        c: "Returning a value moves ownership to the caller",
        s: { code: { hi: 3 }, g: { o: 1 }, gv: { o: 1 }, gl: { o: 1 } },
      },
    ],
  });

  S("4.4", {
    title: "A slice is a view into part of a String",
    actors: {
      code: {
        k: "code",
        x: 40,
        y: 30,
        lines: [
          K("let") + ' s = String::from("hello rust");',
          K("let") + " hello = &s[0..5];",
          K("let") + " rust = &s[6..10];",
        ],
        size: 25,
      },
      row: { k: "row", x: 30, y: 280, cells: ["h", "e", "l", "l", "o", "␣", "r", "u", "s", "t"] },
      ix: { k: "idx", x: 30, y: 362, labels: ["0", "1", "2", "3", "4", "5", "6", "7", "8", "9"] },
      h: { k: "box", x: 30, y: 430, html: "<small>hello: &amp;str</small>start 0, len 5" },
      w: { k: "box", x: 450, y: 430, html: "<small>rust: &amp;str</small>start 6, len 4" },
      n: {
        k: "text",
        x: 60,
        y: 580,
        w: 700,
        html: "No copying: a slice is a pointer and a length. The borrow keeps <code>s</code> alive and unchanged.",
      },
    },
    steps: [
      {
        c: "A String's bytes, with their positions",
        s: { code: { o: 1, hi: 0 }, row: { o: 1 }, ix: { o: 1 } },
      },
      {
        ch: "Slices",
        c: "<code>&s[0..5]</code> borrows bytes 0 to 4; the end is excluded",
        s: { code: { hi: 1 }, row: { hot: [0, 1, 2, 3, 4] }, h: { o: 1 } },
      },
      {
        c: "<code>&s[6..10]</code> borrows the second word",
        q: [
          "How many bytes does <code>&s[6..10]</code> cover?",
          ["4", "5", "10"],
          0,
          "10 - 6 = 4: the range includes 6 and stops before 10.",
        ],
        s: { code: { hi: 2 }, row: { hot: [6, 7, 8, 9] }, w: { o: 1 } },
      },
      { c: "Neither slice copies anything", s: { n: { o: 1 } } },
    ],
  });

  S("5.1", {
    title: "A struct groups named fields",
    actors: {
      code: {
        k: "code",
        x: 40,
        y: 30,
        lines: [
          K("struct") + " User { name: String, active: bool, logins: u64 }",
          K("let mut") + " u = User { name, active: " + K("true") + ", logins: 1 };",
          "u.logins += 1;",
          K("let") + " u2 = User { name: other, ..u };",
        ],
        size: 20,
      },
      t: {
        k: "box",
        x: 60,
        y: 260,
        w: 340,
        html: '<small>u: User</small>name: "ada"<br>active: true<br>logins: 1',
      },
      sh: { k: "text", x: 430, y: 270, w: 340, html: C("name") + " alone: shorthand for " + C("name: name") },
      m: {
        k: "text",
        x: 430,
        y: 380,
        w: 340,
        html: "the whole instance is <code>mut</code>, never one field",
      },
      u2: {
        k: "box",
        x: 60,
        y: 480,
        w: 340,
        html: '<small>u2: User</small>name: "bo"<br>active, logins from u',
      },
    },
    steps: [
      { c: "A struct names each piece of data and its type", s: { code: { o: 1, hi: 0 } } },
      {
        ch: "Create",
        c: "Build an instance by filling every field",
        s: { code: { hi: 1 }, t: { o: 1 }, sh: { o: 1 } },
      },
      {
        ch: "Change",
        c: "Fields are read and changed with a dot",
        q: [
          "What makes <code>u.logins += 1</code> allowed?",
          ["u was declared let mut", "logins is a u64", "Nothing, it fails"],
          0,
          "Mutability belongs to the whole binding, so u must be mut.",
        ],
        s: {
          code: { hi: 2 },
          t: { html: '<small>u: User</small>name: "ada"<br>active: true<br>logins: 2' },
          m: { o: 1 },
        },
      },
      {
        ch: "Update syntax",
        c: "<code>..u</code> fills the remaining fields from another instance",
        s: { code: { hi: 3 }, u2: { o: 1 } },
      },
    ],
  });

  S("5.2", {
    title: "Debug-printing a struct",
    actors: {
      code: {
        k: "code",
        x: 40,
        y: 30,
        lines: [
          "#[derive(Debug)]",
          K("struct") + " Rect { w: u32, h: u32 }",
          'println!("{:?}", r);',
          'println!("{:#?}", r);',
          "dbg!(r.w * 2);",
        ],
        size: 25,
      },
      o1: { k: "out", x: 60, y: 300, html: "" },
      o2: {
        k: "text",
        x: 60,
        y: 380,
        html: C("Rect {<br>&nbsp;&nbsp;&nbsp;&nbsp;w: 30,<br>&nbsp;&nbsp;&nbsp;&nbsp;h: 50,<br>}"),
      },
      o3: { k: "text", x: 60, y: 600, w: 700, html: C("[src/main.rs:9:5] r.w * 2 = 60") },
    },
    steps: [
      {
        c: "<code>#[derive(Debug)]</code> lets a struct be printed for developers",
        s: { code: { o: 1, hi: 0 } },
      },
      {
        ch: "{:?}",
        c: "<code>{:?}</code> prints it on one line",
        s: { code: { hi: 2 }, o1: { o: 1, html: "Rect { w: 30, h: 50 }" } },
      },
      {
        ch: "{:#?}",
        c: "<code>{:#?}</code> pretty-prints, one field per line",
        s: { code: { hi: 3 }, o2: { o: 1 } },
      },
      {
        ch: "dbg!",
        c: "<code>dbg!</code> shows the file, line, expression and value",
        q: [
          "Where does <code>dbg!</code> print?",
          ["To standard error", "To standard output", "Nowhere in release builds"],
          0,
          "dbg! writes to stderr and returns the value, so it can wrap an expression.",
        ],
        s: { code: { hi: 4 }, o3: { o: 1 } },
      },
    ],
  });

  S("5.3", {
    title: "Methods take self, &self or &mut self",
    actors: {
      code: {
        k: "code",
        x: 40,
        y: 30,
        lines: [
          K("impl") + " Counter {",
          "    " + K("fn") + " new() -> Self { Counter { n: 0 } }",
          "    " + K("fn") + " get(&" + K("self") + ") -> u32 { " + K("self") + ".n }",
          "    " + K("fn") + " bump(&" + K("mut self") + ") { " + K("self") + ".n += 1; }",
          "}",
        ],
        size: 24,
      },
      a: { k: "box", x: 60, y: 330, w: 220, html: "<small>Counter::new()</small>no self" },
      b: { k: "box", x: 300, y: 330, w: 200, html: "<small>c.get()</small>&amp;self: read" },
      d: {
        k: "box",
        x: 520,
        y: 330,
        w: 240,
        html: "<small>c.bump()</small>&amp;mut self: change",
        cls: "lo",
      },
      c: { k: "val", x: 60, y: 480, html: "n = 0", w: 200, h: 80 },
    },
    steps: [
      { c: "Methods live in an <code>impl</code> block", s: { code: { o: 1, hi: 0 } } },
      {
        ch: "new",
        c: "An associated function has no self; call it with <code>Counter::new()</code>",
        s: { code: { hi: 1 }, a: { o: 1 }, c: { o: 1 } },
      },
      { ch: "&self", c: "<code>&self</code> only reads the value", s: { code: { hi: 2 }, b: { o: 1 } } },
      {
        ch: "&mut self",
        c: "<code>&mut self</code> may change it",
        q: [
          "What does <code>bump</code> need from the caller?",
          ["A mutable counter: let mut c", "Nothing", "Ownership of c"],
          0,
          "&mut self borrows the counter mutably, so the binding must be mut.",
        ],
        s: { code: { hi: 3 }, d: { o: 1 }, c: { html: "n = 1" } },
      },
    ],
  });

  S("6.1", {
    title: "Option: a value, or no value",
    actors: {
      code: {
        k: "code",
        x: 40,
        y: 30,
        lines: [
          K("enum") + " Option&lt;T&gt; { Some(T), None }",
          K("let") + " a: Option&lt;i32&gt; = Some(5);",
          K("let") + " b: Option&lt;i32&gt; = None;",
          "a + 1",
        ],
        size: 25,
      },
      s: { k: "box", x: 60, y: 280, html: "<small>Some</small>5" },
      n: { k: "box", x: 300, y: 280, html: "<small>None</small>(nothing)", cls: "dim" },
      st: { k: "stamp", x: 60, y: 430, html: "error: cannot add i32 to Option<i32>" },
      m: {
        k: "text",
        x: 60,
        y: 520,
        w: 700,
        html: "Handle both cases with " + C("match") + " before you can use the number: no null crashes",
      },
    },
    steps: [
      { c: "Option is an enum with two variants", s: { code: { o: 1, hi: 0 } } },
      { ch: "Some", c: "<code>Some(5)</code> carries a value", s: { code: { hi: 1 }, s: { o: 1 } } },
      { ch: "None", c: "<code>None</code> means there isn't one", s: { code: { hi: 2 }, n: { o: 1 } } },
      {
        ch: "Not a number",
        c: "An Option isn't the value inside it",
        q: [
          "Does <code>a + 1</code> compile?",
          ["No", "Yes, it gives Some(6)", "Yes, it gives 6"],
          0,
          "The compiler makes you deal with the None case first.",
        ],
        s: { code: { hi: 3 }, st: { o: 1 }, m: { o: 1 } },
      },
    ],
  });

  S("6.3", {
    title: "if let and let…else",
    actors: {
      code: {
        k: "code",
        x: 40,
        y: 30,
        lines: [
          K("if let") + " Some(max) = config_max {",
          '    println!("max is {max}");',
          "}",
          K("let") + " Some(n) = parsed " + K("else") + " { " + K("return") + "; };",
        ],
        size: 25,
      },
      v1: { k: "chip", x: 60, y: 300, html: "Some(3)" },
      m1: { k: "text", x: 260, y: 306, html: "matches: max = 3, block runs" },
      v2: { k: "chip", x: 60, y: 380, html: "None", cls: "lo" },
      m2: { k: "text", x: 260, y: 386, html: "no match: block skipped" },
      le: {
        k: "text",
        x: 60,
        y: 500,
        w: 700,
        html: "let…else: either <code>n</code> is bound for the <b>rest of the function</b>, or the else block must leave (return, break, panic)",
      },
    },
    steps: [
      {
        ch: "if let",
        c: "<code>if let</code> handles just the pattern you care about",
        s: { code: { o: 1, hi: 0 } },
      },
      {
        c: "If the value matches, its contents are bound and the block runs",
        s: { v1: { o: 1 }, m1: { o: 1 } },
      },
      { c: "Otherwise nothing happens (or an else runs)", s: { v2: { o: 1 }, m2: { o: 1 } } },
      {
        ch: "let…else",
        c: "let…else keeps the happy path flat",
        q: [
          "What must the else block of let…else do?",
          ["Leave: return, break or panic", "Give n a default", "Nothing"],
          0,
          "After let…else, n must exist, so the else branch can't fall through.",
        ],
        s: { code: { hi: 3 }, le: { o: 1 } },
      },
    ],
  });

  S("7.1", {
    title: "Packages, crates and crate roots",
    actors: {
      p: { k: "box", x: 60, y: 40, w: 680, html: "<small>package (Cargo.toml)</small>&nbsp;" },
      b: { k: "box", x: 100, y: 160, w: 280, html: "<small>binary crate</small>src/main.rs: has main" },
      l: {
        k: "box",
        x: 420,
        y: 160,
        w: 280,
        html: "<small>library crate</small>src/lib.rs: no main",
        cls: "lo",
      },
      x: { k: "box", x: 100, y: 300, w: 280, html: "<small>more binaries</small>src/bin/*.rs" },
      n: {
        k: "text",
        x: 60,
        y: 450,
        w: 700,
        html: "At most one library, any number of binaries. Put the logic in the library so it can be tested and reused.",
      },
    },
    steps: [
      { c: "A package is what Cargo.toml describes", s: { p: { o: 1 } } },
      { ch: "Binary", c: "<code>src/main.rs</code> is the root of a binary crate", s: { b: { o: 1 } } },
      {
        ch: "Library",
        c: "<code>src/lib.rs</code> is the root of a library crate",
        q: [
          "How many library crates can one package have?",
          ["At most one", "Any number", "Exactly two"],
          0,
          "One library, but as many binaries as you like.",
        ],
        s: { l: { o: 1 } },
      },
      { c: "Extra programs go in src/bin/", s: { x: { o: 1 }, n: { o: 1 } } },
    ],
  });

  S("7.2", {
    title: "Private by default; pub opens a door",
    actors: {
      code: {
        k: "code",
        x: 40,
        y: 30,
        lines: [
          K("mod") + " house {",
          "    " + K("pub fn") + " doorbell() {}",
          "    " + K("fn") + " safe() {}",
          "}",
          "house::doorbell(); house::safe();",
        ],
        size: 25,
      },
      hs: {
        k: "box",
        x: 200,
        y: 330,
        w: 400,
        html: "<small>mod house</small>pub doorbell &nbsp;·&nbsp; safe",
      },
      ok: { k: "text", x: 60, y: 480, html: C("house::doorbell()") + ' <b class="an-ok">ok</b>' },
      no: {
        k: "text",
        x: 60,
        y: 550,
        w: 700,
        html: C("house::safe()") + ' <b class="an-no">error: function `safe` is private</b>',
      },
    },
    steps: [
      { c: "A module groups items", s: { code: { o: 1, hi: 0 }, hs: { o: 1 } } },
      {
        ch: "pub",
        c: "Items marked <code>pub</code> can be used from outside",
        s: { code: { hi: 4 }, ok: { o: 1 } },
      },
      {
        ch: "Private",
        c: "Everything else is private to the module",
        q: [
          "Can main call <code>house::safe()</code>?",
          ["No", "Yes", "Only with use"],
          0,
          "safe has no pub, so only code inside house (and its children) can call it.",
        ],
        s: { no: { o: 1 } },
      },
    ],
  });

  S("7.3", {
    title: "use makes a shortcut",
    actors: {
      code: {
        k: "code",
        x: 40,
        y: 30,
        lines: [
          "crate::front::hosting::seat();",
          K("use") + " crate::front::hosting;",
          "hosting::seat();",
          K("use") + " std::collections::HashMap " + K("as") + " Map;",
        ],
        size: 24,
      },
      tree: {
        k: "text",
        x: 60,
        y: 260,
        html: C("crate") + " → " + C("front") + " → " + C("hosting") + " → " + C("seat"),
      },
      abs: { k: "lbl", x: 60, y: 320, html: "an absolute path starts at crate" },
      sh: {
        k: "text",
        x: 60,
        y: 420,
        w: 700,
        html: "After <code>use</code>, the short name works in this scope",
      },
      as: { k: "text", x: 60, y: 520, w: 700, html: C("as") + " picks a different local name" },
    },
    steps: [
      {
        ch: "Paths",
        c: "A full path names every module from the crate root",
        s: { code: { o: 1, hi: 0 }, tree: { o: 1 }, abs: { o: 1 } },
      },
      {
        ch: "use",
        c: "<code>use</code> brings a name into scope",
        q: [
          "After <code>use crate::front::hosting;</code>, how do you call seat?",
          ["hosting::seat()", "seat() only", "crate::seat()"],
          0,
          "The module hosting is now in scope, so you write hosting::seat().",
        ],
        s: { code: { hi: 2 }, sh: { o: 1 } },
      },
      { ch: "as", c: "<code>as</code> renames an import", s: { code: { hi: 3 }, as: { o: 1 } } },
    ],
  });

  S("7.4", {
    title: "mod name; loads the module from a file",
    actors: {
      code: {
        k: "code",
        x: 40,
        y: 30,
        lines: [Cm("// src/lib.rs"), K("mod") + " front;", K("pub use") + " front::hosting;"],
        size: 26,
      },
      f1: { k: "box", x: 60, y: 260, w: 300, html: "<small>src/front.rs</small>pub mod hosting;" },
      f2: { k: "box", x: 420, y: 260, w: 320, html: "<small>src/front/hosting.rs</small>pub fn seat() {}" },
      a: { k: "arrow", x: 365, y: 300, x2: 415, y2: 300 },
      n: {
        k: "text",
        x: 60,
        y: 430,
        w: 700,
        html:
          "The paths stay the same: " +
          C("front::hosting::seat") +
          ". Only where the code lives has changed.",
      },
    },
    steps: [
      {
        c: "<code>mod front;</code> with a semicolon means: the body is in another file",
        s: { code: { o: 1, hi: 1 } },
      },
      { c: "Cargo looks for <code>src/front.rs</code>", s: { f1: { o: 1 } } },
      {
        c: "A nested module lives in a folder named after its parent",
        q: [
          "Where does <code>hosting</code> go?",
          ["src/front/hosting.rs", "src/hosting.rs", "src/lib/hosting.rs"],
          0,
          "Child modules live in a folder named after the parent module.",
        ],
        s: { a: { o: 1 }, f2: { o: 1 } },
      },
      { c: "Moving code into files doesn't change any path", s: { n: { o: 1 } } },
    ],
  });
  S("8.1", {
    title: "A Vec grows; get is the safe way to look",
    actors: {
      code: {
        k: "code",
        x: 40,
        y: 30,
        lines: [K("let mut") + " v = vec![10, 20];", "v.push(30);", "v[5]", "v.get(5)"],
      },
      row: { k: "row", x: 80, y: 280, cells: ["10", "20"] },
      ix: { k: "idx", x: 80, y: 362, labels: ["0", "1", "2"] },
      hp: { k: "lbl", x: 360, y: 302, html: "on the heap: room to grow" },
      st: { k: "stamp", x: 80, y: 440, html: "panic: index out of bounds" },
      g: { k: "val", x: 80, y: 540, html: "None", w: 160, h: 80 },
      gl: { k: "text", x: 270, y: 556, w: 500, html: "get returns an Option: no panic" },
    },
    steps: [
      {
        c: "A vector holds values of one type",
        s: { code: { o: 1, hi: 0 }, row: { o: 1 }, ix: { o: 1 }, hp: { o: 1 } },
      },
      {
        ch: "push",
        c: "<code>push</code> adds to the end",
        s: { code: { hi: 1 }, row: { cells: ["10", "20", "30"], hot: 2 } },
      },
      {
        ch: "Indexing",
        c: "Indexing past the end panics",
        s: { code: { hi: 2 }, row: { hot: null }, st: { o: 1 } },
      },
      {
        ch: "get",
        c: "<code>get</code> asks instead",
        q: [
          "What is <code>v.get(5)</code>?",
          ["None", "A panic", "0"],
          0,
          "get returns Some(&value) or None, so a missing index is just a case to handle.",
        ],
        s: { code: { hi: 3 }, g: { o: 1 }, gl: { o: 1 } },
      },
    ],
  });

  S("8.2", {
    title: "A String is UTF-8 bytes",
    actors: {
      code: {
        k: "code",
        x: 40,
        y: 30,
        lines: [K("let") + ' s = String::from("café");', "s.len()", "s.chars().count()", "s[0]"],
      },
      by: { k: "row", x: 80, y: 280, cells: ["c", "a", "f", "é", "·"] },
      bl: { k: "lbl", x: 80, y: 250, html: "bytes" },
      note: { k: "text", x: 450, y: 290, w: 330, html: "é takes two bytes" },
      l: { k: "text", x: 80, y: 410, html: C("len()") + " = 5 bytes, " + C("chars().count()") + " = 4" },
      st: { k: "stamp", x: 80, y: 520, html: "error: String cannot be indexed by an integer" },
      w: {
        k: "text",
        x: 80,
        y: 600,
        w: 680,
        html: "byte 0, char 0? Rust makes you say: <code>.bytes()</code> or <code>.chars()</code>",
      },
    },
    steps: [
      { c: '"café" is stored as UTF-8 bytes', s: { code: { o: 1, hi: 0 }, by: { o: 1 }, bl: { o: 1 } } },
      { c: "The é needs two bytes", s: { by: { hot: [3, 4] }, note: { o: 1 } } },
      {
        ch: "Lengths",
        c: "<code>len()</code> counts bytes; <code>chars()</code> walks characters",
        q: [
          'What is <code>"café".len()</code>?',
          ["5", "4", "6"],
          0,
          "len is in bytes, and é is two of them.",
        ],
        s: { code: { hi: 2 }, l: { o: 1 } },
      },
      {
        ch: "No s[0]",
        c: "So a plain number index is refused",
        s: { code: { hi: 3 }, st: { o: 1 }, w: { o: 1 } },
      },
    ],
  });

  S("8.3", {
    title: "HashMap and the entry API",
    actors: {
      code: {
        k: "code",
        x: 40,
        y: 30,
        lines: [
          K("let mut") + " counts = HashMap::new();",
          K("for") + " w " + K("in") + ' "a b a".split_whitespace() {',
          "    *counts.entry(w).or_insert(0) += 1;",
          "}",
        ],
        size: 24,
      },
      k1: { k: "chip", x: 80, y: 300, html: '"a"' },
      v1: { k: "val", x: 260, y: 290, html: "0", w: 90, h: 76 },
      k2: { k: "chip", x: 80, y: 400, html: '"b"' },
      v2: { k: "val", x: 260, y: 390, html: "0", w: 90, h: 76 },
      cur: { k: "lbl", x: 400, y: 320, html: "" },
      n: {
        k: "text",
        x: 80,
        y: 520,
        w: 680,
        html: "<code>entry(w).or_insert(0)</code>: find the slot, inserting 0 if it is new, then add 1",
      },
    },
    steps: [
      { c: "An empty map from words to counts", s: { code: { o: 1, hi: 0 } } },
      {
        ch: "New key",
        c: '"a" is new: <code>or_insert(0)</code> creates it, then += 1',
        s: { code: { hi: 2 }, k1: { o: 1 }, v1: { o: 1, html: "1" }, n: { o: 1 } },
      },
      { c: '"b" is new too', s: { k2: { o: 1 }, v2: { o: 1, html: "1" } } },
      {
        ch: "Existing key",
        c: '"a" again: the slot exists, so it is just incremented',
        q: [
          'What is the count for "a" at the end?',
          ["2", "1", "3"],
          0,
          'or_insert only inserts when the key is missing; the second "a" adds 1 to the existing 1.',
        ],
        s: { v1: { html: "2" }, k1: { cls: "lo" } },
      },
    ],
  });

  S("9.1", {
    title: "panic! stops the program",
    actors: {
      code: {
        k: "code",
        x: 40,
        y: 30,
        lines: [
          K("fn") + " main() {",
          "    " + K("let") + " v = vec![1, 2, 3];",
          "    v[99];",
          '    println!("never");',
          "}",
        ],
      },
      p: {
        k: "err",
        x: 40,
        y: 330,
        html: "thread 'main' panicked at src/main.rs:3:5:<br><b>index out of bounds: the len is 3 but the index is 99</b>",
      },
      bt: {
        k: "text",
        x: 60,
        y: 480,
        w: 700,
        html: C("RUST_BACKTRACE=1 cargo run") + " shows the chain of calls that led there",
      },
      n: { k: "card", x: 40, y: 590, html: "Panics are for bugs. Expected failures return a Result." },
    },
    steps: [
      { c: "Indexing past the end is a bug in the program", s: { code: { o: 1, hi: 2 } } },
      {
        ch: "The message",
        c: "The program panics: message, file and line",
        q: [
          'Does <code>println!("never")</code> run?',
          ["No", "Yes", "Only in release builds"],
          0,
          "A panic unwinds and ends the thread before the next line.",
        ],
        s: { p: { o: 1 } },
      },
      { ch: "Backtrace", c: "A backtrace shows how you got there", s: { bt: { o: 1 } } },
      { c: "Use panic for broken assumptions, not for bad input", s: { n: { o: 1 } } },
    ],
  });

  S("9.3", {
    title: "Panic for bugs, Result for expected failures",
    actors: {
      l: {
        k: "box",
        x: 40,
        y: 60,
        w: 340,
        html: "<small>panic!</small>a bug: an index you calculated is wrong, a broken promise",
      },
      r: {
        k: "box",
        x: 420,
        y: 60,
        w: 340,
        html: "<small>Result</small>expected: bad input, a missing file, a network error",
        cls: "lo",
      },
      code: {
        k: "code",
        x: 40,
        y: 300,
        lines: [
          K("pub struct") + " Guess { value: i32 }",
          K("impl") + " Guess {",
          "    " + K("pub fn") + " new(v: i32) -> Result&lt;Guess, String&gt; { … }",
          "}",
        ],
        size: 22,
      },
      n: {
        k: "text",
        x: 60,
        y: 480,
        w: 700,
        html: "Private field + checking constructor: every Guess that exists is valid, so nothing else needs to check",
      },
    },
    steps: [
      { c: "Ask: is this failure a bug, or something that will happen?", s: { l: { o: 1 }, r: { o: 1 } } },
      {
        ch: "In types",
        c: "Better still, make invalid values impossible",
        q: [
          "A user types 200 for a 1-100 guess. Panic or Result?",
          ["Result", "Panic", "Neither"],
          0,
          "Bad input is expected, so the caller should get a chance to handle it.",
        ],
        s: { code: { o: 1, hi: 2 } },
      },
      { c: "A private field means the constructor is the only way in", s: { code: { hi: 0 }, n: { o: 1 } } },
    ],
  });

  S("10.1", {
    title: "One function for many types",
    actors: {
      code: {
        k: "code",
        x: 40,
        y: 30,
        lines: [
          K("fn") + " largest&lt;T: PartialOrd&gt;(list: &[T]) -> &T { … }",
          "largest(&[3, 8, 1])",
          "largest(&['q', 'z', 'a'])",
        ],
        size: 23,
      },
      t: { k: "lbl", x: 60, y: 200, html: "T: any type that can be compared" },
      i: { k: "box", x: 60, y: 280, html: "<small>T = i32</small>8" },
      c: { k: "box", x: 300, y: 280, html: "<small>T = char</small>'z'" },
      m: {
        k: "text",
        x: 60,
        y: 430,
        w: 700,
        html: "The compiler writes a separate copy for each type used (monomorphisation), so generics cost nothing at run time",
      },
    },
    steps: [
      {
        c: "<code>&lt;T&gt;</code> is a type parameter; the bound says what T must support",
        s: { code: { o: 1, hi: 0 }, t: { o: 1 } },
      },
      { ch: "Many types", c: "The same function works on numbers…", s: { code: { hi: 1 }, i: { o: 1 } } },
      { c: "…and on characters", s: { code: { hi: 2 }, c: { o: 1 } } },
      {
        ch: "Zero cost",
        c: "Each use is compiled for its own type",
        q: [
          "Why the bound <code>T: PartialOrd</code>?",
          ["largest compares items with >", "To make it faster", "Generics always need it"],
          0,
          "A bound states exactly what the code does with T; here it compares.",
        ],
        s: { m: { o: 1 } },
      },
    ],
  });

  S("10.2", {
    title: "A trait is shared behaviour",
    actors: {
      code: {
        k: "code",
        x: 40,
        y: 30,
        lines: [
          K("trait") + " Summary {",
          "    " + K("fn") + " author(&" + K("self") + ") -> String;",
          "    " + K("fn") + " summarize(&" + K("self") + ") -> String {",
          '        format!("(Read more from {}…)", ' + K("self") + ".author())",
          "    }",
          "}",
        ],
        size: 21,
      },
      t: { k: "box", x: 60, y: 260, html: '<small>impl Summary for Tweet</small>author → "@ada"' },
      p: { k: "box", x: 420, y: 260, html: '<small>impl Summary for Post</small>author → "Bo"' },
      r: {
        k: "text",
        x: 60,
        y: 400,
        w: 700,
        html: C("tweet.summarize()") + " → (Read more from @ada…) &nbsp; <i>default method, for free</i>",
      },
      b: {
        k: "text",
        x: 60,
        y: 520,
        w: 700,
        html: C("fn notify(item: &impl Summary)") + " accepts any type that implements it",
      },
    },
    steps: [
      { c: "A trait lists methods a type must provide", s: { code: { o: 1, hi: 1 } } },
      {
        ch: "Implement",
        c: "Each type writes its own version of the required method",
        s: { t: { o: 1 }, p: { o: 1 } },
      },
      {
        ch: "Default",
        c: "A default method is inherited and can call the required ones",
        q: [
          "Does Tweet have to write summarize?",
          ["No, the default is used", "Yes", "Only if it writes author"],
          0,
          "Default methods come for free; a type may override them.",
        ],
        s: { code: { hi: 2 }, r: { o: 1 } },
      },
      { ch: "Bounds", c: "Use traits to accept many types", s: { b: { o: 1 } } },
    ],
  });

  S("10.4", {
    title: "Lifetimes, types, then bounds",
    actors: {
      code: {
        k: "code",
        x: 40,
        y: 30,
        lines: [
          K("fn") + " longest_with&lt;'a, T&gt;(x: &'a str, y: &'a str,",
          "                    note: T) -> &'a str",
          K("where"),
          "    T: Display,",
        ],
        size: 22,
      },
      o: { k: "row", x: 60, y: 260, cells: ["'a", "T"] },
      ol: { k: "text", x: 240, y: 270, html: "lifetimes first, then types" },
      w: {
        k: "text",
        x: 60,
        y: 380,
        w: 700,
        html: C("where") + " keeps the bounds out of the way of the signature",
      },
      c: {
        k: "text",
        x: 60,
        y: 480,
        w: 700,
        html: "The compiler checks each part on its own: T must be Display, and the result lives as long as both inputs",
      },
    },
    steps: [
      { c: "A signature can mix a lifetime, a type parameter and a bound", s: { code: { o: 1, hi: 0 } } },
      { ch: "Order", c: "Inside the angle brackets: lifetimes come first", s: { o: { o: 1 }, ol: { o: 1 } } },
      {
        ch: "where",
        c: "A <code>where</code> clause lists the bounds after the signature",
        q: [
          "What does <code>T: Display</code> allow inside the function?",
          ["Printing note with {}", "Returning note", "Comparing note"],
          0,
          "Display is the trait behind {} formatting.",
        ],
        s: { code: { hi: 3 }, w: { o: 1 } },
      },
      { c: "Each piece is checked independently", s: { c: { o: 1 } } },
    ],
  });

  S("11.1", {
    title: "A test is a function that panics when it fails",
    actors: {
      code: {
        k: "code",
        x: 40,
        y: 30,
        lines: [
          "#[cfg(test)]",
          K("mod") + " tests {",
          "    #[test]",
          "    " + K("fn") + " adds() { assert_eq!(2 + 2, 4); }",
          "    #[test]",
          "    " + K("fn") + " wrong() { assert_eq!(2 + 2, 5); }",
          "}",
        ],
        size: 23,
      },
      out: {
        k: "text",
        x: 60,
        y: 380,
        html:
          C("test tests::adds ... ") +
          '<b class="an-ok">ok</b><br>' +
          C("test tests::wrong ... ") +
          '<b class="an-no">FAILED</b>',
      },
      d: {
        k: "err",
        x: 40,
        y: 500,
        html: "assertion `left == right` failed<br>&nbsp;&nbsp;left: 4<br>&nbsp;right: 5",
      },
    },
    steps: [
      {
        c: "Tests live in a module that is only compiled for <code>cargo test</code>",
        s: { code: { o: 1, hi: 0 } },
      },
      {
        ch: "#[test]",
        c: "Each <code>#[test]</code> function is run; finishing means it passed",
        s: { code: { hi: 3 } },
      },
      {
        ch: "Failing",
        c: "A panic, such as a failed assertion, means it failed",
        q: [
          "What does a failing <code>assert_eq!</code> show?",
          ["Both values, left and right", "Only 'FAILED'", "Nothing"],
          0,
          "assert_eq! prints both sides, which is why it beats assert!(a == b).",
        ],
        s: { code: { hi: 5 }, out: { o: 1 } },
      },
      { c: "The report shows both values", s: { d: { o: 1 } } },
    ],
  });

  S("11.2", {
    title: "Choosing which tests run, and how",
    actors: {
      a: {
        k: "text",
        x: 60,
        y: 60,
        w: 700,
        html: C("cargo test add") + " &nbsp; runs only tests whose name contains add",
      },
      b: {
        k: "text",
        x: 60,
        y: 160,
        w: 700,
        html: C("cargo test -- --test-threads=1") + " &nbsp; one at a time instead of in parallel",
      },
      c: {
        k: "text",
        x: 60,
        y: 260,
        w: 700,
        html: C("cargo test -- --show-output") + " &nbsp; shows println! from passing tests",
      },
      d: {
        k: "text",
        x: 60,
        y: 360,
        w: 700,
        html: C("#[ignore]") + " skips slow tests; " + C("cargo test -- --ignored") + " runs them",
      },
      n: { k: "card", x: 40, y: 500, html: "Options after -- go to the test program, not to Cargo." },
    },
    steps: [
      { ch: "Filter", c: "A name filter picks tests", s: { a: { o: 1 } } },
      { ch: "Threads", c: "Tests run in parallel by default", s: { b: { o: 1 } } },
      {
        ch: "Output",
        c: "Output of passing tests is captured",
        q: [
          "Do you see println! from a passing test by default?",
          ["No", "Yes", "Only for failures and ignored tests"],
          0,
          "Output is captured for passing tests; --show-output displays it.",
        ],
        s: { c: { o: 1 } },
      },
      { ch: "Ignore", c: "Slow tests can be skipped and run on demand", s: { d: { o: 1 }, n: { o: 1 } } },
    ],
  });

  S("11.3", {
    title: "Unit tests inside, integration tests outside",
    actors: {
      lib: {
        k: "box",
        x: 60,
        y: 60,
        w: 340,
        html: "<small>src/lib.rs</small>pub fn add · fn helper<br>#[cfg(test)] mod tests",
      },
      u: { k: "text", x: 430, y: 80, w: 340, html: "unit tests can test private helper" },
      it: { k: "box", x: 60, y: 260, w: 340, html: "<small>tests/api.rs</small>use mylib::add;", cls: "lo" },
      i: {
        k: "text",
        x: 430,
        y: 280,
        w: 340,
        html: "integration tests see only the public API, as users do",
      },
      cm: {
        k: "text",
        x: 60,
        y: 440,
        w: 700,
        html: "Shared setup for integration tests: " + C("tests/common/mod.rs"),
      },
    },
    steps: [
      { ch: "Unit", c: "Unit tests sit beside the code they test", s: { lib: { o: 1 }, u: { o: 1 } } },
      {
        ch: "Integration",
        c: "Files in <code>tests/</code> are separate crates that use your library",
        q: [
          "Can a test in <code>tests/</code> call a private function?",
          ["No", "Yes", "Only with use"],
          0,
          "Integration tests are outside the crate, so only pub items are visible.",
        ],
        s: { it: { o: 1 }, i: { o: 1 } },
      },
      { c: "Helpers they share go in a common module", s: { cm: { o: 1 } } },
    ],
  });

  S("12.1", {
    title: "Arguments in, file contents out",
    actors: {
      cmd: { k: "text", x: 40, y: 40, html: C("$ cargo run -- to poem.txt") },
      a: { k: "row", x: 60, y: 140, cells: ["exe", "to", "txt"] },
      al: { k: "lbl", x: 330, y: 162, html: "args: Vec&lt;String&gt;" },
      code: {
        k: "code",
        x: 40,
        y: 260,
        lines: [
          K("let") + " args: Vec&lt;String&gt; = env::args().collect();",
          K("let") + " query = &args[1];",
          K("let") + ' text = fs::read_to_string(&args[2]).expect("read");',
        ],
        size: 20,
      },
      w: {
        k: "text",
        x: 60,
        y: 480,
        w: 700,
        html: "This first version panics on a missing argument or file: the next lesson fixes that",
      },
    },
    steps: [
      { c: "Words after <code>--</code> go to your program", s: { cmd: { o: 1 } } },
      {
        ch: "args",
        c: "<code>env::args()</code> collected into a Vec: item 0 is the program",
        s: { a: { o: 1 }, al: { o: 1 }, code: { o: 1, hi: 0 } },
      },
      {
        c: "So the query is <code>args[1]</code>",
        q: [
          "Which item is the file name?",
          ["args[2]", "args[1]", "args[0]"],
          0,
          "0 is the program, 1 the query, 2 the file path.",
        ],
        s: { code: { hi: 1 }, a: { hot: 1 } },
      },
      {
        ch: "Read",
        c: "<code>read_to_string</code> loads the whole file",
        s: { code: { hi: 2 }, a: { hot: 2 }, w: { o: 1 } },
      },
    ],
  });

  S("12.2", {
    title: "Config::build, run, and a thin main",
    actors: {
      m: {
        k: "box",
        x: 60,
        y: 60,
        w: 680,
        html: "<small>main</small>collects args, calls build and run, reports errors",
      },
      b: {
        k: "box",
        x: 60,
        y: 200,
        w: 320,
        html: "<small>Config::build</small>Result&lt;Config, &amp;str&gt;",
      },
      r: {
        k: "box",
        x: 420,
        y: 200,
        w: 320,
        html: "<small>run</small>Result&lt;(), Box&lt;dyn Error&gt;&gt;",
        cls: "lo",
      },
      e1: {
        k: "text",
        x: 60,
        y: 360,
        w: 700,
        html: 'Missing argument → Err("not enough arguments") → main prints it and exits with code 1',
      },
      e2: {
        k: "text",
        x: 60,
        y: 510,
        w: 700,
        html: "Missing file → <code>?</code> in run passes the error up → main prints it, exit code 1",
      },
    },
    steps: [
      { c: "main only wires things together", s: { m: { o: 1 } } },
      {
        ch: "build",
        c: "<code>Config::build</code> checks the arguments and returns a Result",
        s: { b: { o: 1 } },
      },
      {
        ch: "run",
        c: "<code>run</code> holds the logic and returns errors with <code>?</code>",
        s: { r: { o: 1 } },
      },
      {
        ch: "Errors",
        c: "Every failure ends up in main as a message and exit code 1",
        q: [
          "What exit code does a failed run report?",
          ["1", "0", "It panics instead"],
          0,
          "A non-zero exit code tells scripts the program failed.",
        ],
        s: { e1: { o: 1 }, e2: { o: 1 } },
      },
    ],
  });

  S("12.3", {
    title: "Write the failing test first",
    actors: {
      t: {
        k: "code",
        x: 40,
        y: 30,
        lines: [
          "#[test]",
          K("fn") + " one_result() {",
          '    assert_eq!(vec!["safe, fast, productive."],',
          '               search("duct", CONTENTS));',
          "}",
        ],
        size: 21,
      },
      r: {
        k: "text",
        x: 60,
        y: 270,
        html: '<b class="an-no">fails</b>: search doesn\'t exist (or returns nothing)',
      },
      f: {
        k: "code",
        x: 40,
        y: 360,
        lines: [
          K("fn") + " search&lt;'a&gt;(query: &str, contents: &'a str)",
          "    -> Vec&lt;&'a str&gt; {",
          "    " + Cm("// loop over lines, push matches"),
          "}",
        ],
        size: 21,
      },
      g: {
        k: "text",
        x: 60,
        y: 560,
        w: 700,
        html: '<b class="an-ok">passes</b>: stop, then tidy up with the test as a safety net',
      },
    },
    steps: [
      { ch: "Red", c: "First the test: it says exactly what search should return", s: { t: { o: 1 } } },
      { c: "It fails, because the code isn't written yet", s: { r: { o: 1 } } },
      {
        ch: "Green",
        c: "Write just enough code to make it pass",
        q: [
          "Why does the result need the lifetime 'a?",
          ["The returned slices borrow from contents", "Tests need lifetimes", "Vec always needs one"],
          0,
          "The lines returned point into contents, and 'a says so.",
        ],
        s: { f: { o: 1 } },
      },
      { ch: "Refactor", c: "Then improve the code, re-running the test", s: { g: { o: 1 } } },
    ],
  });

  S("12.4", {
    title: "A flag from the environment; errors to stderr",
    actors: {
      code: {
        k: "code",
        x: 40,
        y: 30,
        lines: [K("let") + ' ignore_case = env::var("IGNORE_CASE").is_ok();', 'eprintln!("Problem: {err}");'],
        size: 23,
      },
      e1: { k: "text", x: 60, y: 220, w: 700, html: C("IGNORE_CASE=1 cargo run") + " → true" },
      e2: { k: "text", x: 60, y: 290, html: C("cargo run") + " → false" },
      o: { k: "box", x: 60, y: 420, w: 320, html: "<small>stdout (println!)</small>results → output.txt" },
      e: {
        k: "box",
        x: 420,
        y: 420,
        w: 320,
        html: "<small>stderr (eprintln!)</small>errors → your screen",
        cls: "lo",
      },
    },
    steps: [
      {
        ch: "env::var",
        c: "<code>env::var</code> returns Ok if the variable is set",
        s: { code: { o: 1, hi: 0 }, e1: { o: 1 } },
      },
      { c: "Not set: Err, so the flag is false", s: { e2: { o: 1 } } },
      {
        ch: "stderr",
        c: "Results go to standard output, errors to standard error",
        q: [
          "With <code>cargo run &gt; output.txt</code>, where do error messages go?",
          ["To the screen", "Into output.txt", "Nowhere"],
          0,
          "> redirects only stdout; eprintln! writes to stderr, which stays on screen.",
        ],
        s: { code: { hi: 1 }, o: { o: 1 }, e: { o: 1 } },
      },
    ],
  });

  S("13.1", {
    title: "A closure captures what it uses",
    actors: {
      code: {
        k: "code",
        x: 40,
        y: 30,
        lines: [
          K("let") + " limit = 3;",
          K("let") + " small = |x: i32| x &lt; limit;",
          "small(2)",
          K("let") + " owned = " + K("move") + ' || println!("{limit}");',
        ],
        size: 25,
      },
      lt: { k: "name", x: 60, y: 300, html: "limit" },
      lv: { k: "val", x: 180, y: 280, html: "3", w: 90, h: 76 },
      cl: { k: "box", x: 420, y: 280, w: 320, html: "<small>closure small</small>|x| x &lt; limit" },
      ar: { k: "arrow", x: 415, y: 330, x2: 280, y2: 320 },
      r: { k: "val", x: 420, y: 420, html: "true", w: 140, h: 76 },
      mv: {
        k: "text",
        x: 60,
        y: 540,
        w: 700,
        html:
          C("move") +
          " copies or moves the captured values into the closure, so it can outlive this scope (a thread, for example)",
      },
    },
    steps: [
      { c: "A variable in scope", s: { code: { o: 1, hi: 0 }, lt: { o: 1 }, lv: { o: 1 } } },
      {
        ch: "Capture",
        c: "A closure is an unnamed function that can use variables around it",
        s: { code: { hi: 1 }, cl: { o: 1 }, ar: { o: 1 } },
      },
      {
        c: "Call it like a function",
        q: ["What is <code>small(2)</code>?", ["true", "false", "3"], 0, "2 < limit, and limit is 3."],
        s: { code: { hi: 2 }, r: { o: 1 } },
      },
      {
        ch: "move",
        c: "<code>move</code> makes the closure own what it captures",
        s: { code: { hi: 3 }, mv: { o: 1 } },
      },
    ],
  });

  S("13.3", {
    title: "From a for loop to an iterator chain",
    actors: {
      loop: {
        k: "code",
        x: 40,
        y: 30,
        lines: [
          K("let mut") + " results = Vec::new();",
          K("for") + " line " + K("in") + " contents.lines() {",
          "    " + K("if") + " line.contains(query) { results.push(line); }",
          "}",
        ],
        size: 22,
      },
      ch: {
        k: "code",
        x: 40,
        y: 270,
        lines: ["contents.lines()", "    .filter(|line| line.contains(query))", "    .collect()"],
        size: 24,
      },
      n: {
        k: "text",
        x: 60,
        y: 450,
        w: 700,
        html: "Same result, no mutable Vec to manage. The chain compiles to the same fast loop: iterators are zero-cost.",
      },
      a: {
        k: "text",
        x: 60,
        y: 580,
        w: 700,
        html:
          C("build(mut args: impl Iterator<Item = String>)").replace("<", "&lt;") +
          " takes the arguments without cloning",
      },
    },
    steps: [
      { ch: "The loop", c: "The search, written as a loop that pushes matches", s: { loop: { o: 1 } } },
      { ch: "The chain", c: "The same search as an iterator chain", s: { ch: { o: 1, hi: 1 } } },
      {
        c: "<code>filter</code> keeps matching lines; <code>collect</code> builds the Vec",
        q: [
          "Is the iterator version slower?",
          ["No, it compiles to an equally fast loop", "Yes, much slower", "Only in debug builds"],
          0,
          "Rust's iterators are zero-cost abstractions.",
        ],
        s: { ch: { hi: 2 }, n: { o: 1 } },
      },
      {
        ch: "Arguments",
        c: "<code>Config::build</code> can take the arguments iterator directly",
        s: { a: { o: 1 } },
      },
    ],
  });
  S("14.1", {
    title: "Profiles, and docs that are tested",
    actors: {
      d: { k: "box", x: 60, y: 60, w: 320, html: "<small>dev (cargo build)</small>opt-level 0: builds fast" },
      r: {
        k: "box",
        x: 420,
        y: 60,
        w: 320,
        html: "<small>release (--release)</small>opt-level 3: runs fast",
        cls: "lo",
      },
      code: {
        k: "code",
        x: 40,
        y: 230,
        lines: [
          "/// Adds one.",
          "/// # Examples",
          "/// ```",
          "/// assert_eq!(my_crate::add_one(5), 6);",
          "/// ```",
          K("pub fn") + " add_one(x: i32) -> i32 { x + 1 }",
        ],
        size: 22,
      },
      t: {
        k: "text",
        x: 60,
        y: 560,
        w: 700,
        html: C("cargo test") + " runs that example too, so the docs can't go stale",
      },
    },
    steps: [
      {
        ch: "Profiles",
        c: "Two build profiles: quick to compile, or quick to run",
        s: { d: { o: 1 }, r: { o: 1 } },
      },
      {
        ch: "Doc comments",
        c: "<code>///</code> comments are Markdown docs for the item below",
        s: { code: { o: 1, hi: 0 } },
      },
      { c: "An Examples section shows how to call it", s: { code: { hi: 3 } } },
      {
        ch: "Doc tests",
        c: "Code in doc comments is compiled and run as a test",
        q: [
          "What happens if the example's answer is wrong?",
          ["cargo test fails", "The docs show a warning", "Nothing"],
          0,
          "Doc examples are real tests.",
        ],
        s: { t: { o: 1 } },
      },
    ],
  });

  S("14.2", {
    title: "A clean public API, then publish",
    actors: {
      in: {
        k: "box",
        x: 60,
        y: 60,
        w: 340,
        html: "<small>inside</small>art::kinds::Primary<br>art::utils::mix",
      },
      pu: {
        k: "code",
        x: 430,
        y: 60,
        lines: [K("pub use") + " kinds::Primary;", K("pub use") + " utils::mix;"],
        size: 22,
        w: 350,
      },
      out: {
        k: "box",
        x: 60,
        y: 240,
        w: 340,
        html: "<small>users write</small>use art::{Primary, mix};",
        cls: "lo",
      },
      st: {
        k: "text",
        x: 60,
        y: 400,
        w: 700,
        html:
          C("cargo publish --dry-run") +
          " first; a version on crates.io is permanent (it can be yanked, not deleted)",
      },
    },
    steps: [
      { c: "Your internal module layout may be deep", s: { in: { o: 1 } } },
      { ch: "pub use", c: "<code>pub use</code> re-exports items at the top", s: { pu: { o: 1 } } },
      { c: "So users get short, stable paths", s: { out: { o: 1 } } },
      {
        ch: "Publish",
        c: "Check, then publish",
        q: [
          "Can you delete a published version?",
          ["No, only yank it", "Yes", "Only within a day"],
          0,
          "Yanking stops new projects from choosing it, but existing ones keep working.",
        ],
        s: { st: { o: 1 } },
      },
    ],
  });

  S("14.3", {
    title: "A workspace shares one lock file and target",
    actors: {
      w: {
        k: "box",
        x: 60,
        y: 60,
        w: 680,
        html: '<small>workspace/Cargo.toml</small>[workspace] members = ["adder", "add_one"]',
      },
      a: { k: "box", x: 100, y: 200, w: 260, html: "<small>adder (binary)</small>depends on add_one" },
      b: { k: "box", x: 440, y: 200, w: 260, html: "<small>add_one (library)</small>", cls: "lo" },
      ar: { k: "arrow", x: 365, y: 240, x2: 435, y2: 240 },
      s: { k: "text", x: 60, y: 350, w: 700, html: "One Cargo.lock, one target/ folder for all members" },
      p: {
        k: "text",
        x: 60,
        y: 450,
        w: 700,
        html: C("cargo run -p adder") + " picks a member; " + C("cargo install ripgrep") + " installs a tool",
      },
    },
    steps: [
      { c: "A workspace lists several packages", s: { w: { o: 1 } } },
      {
        ch: "Members",
        c: "Members depend on each other by path",
        s: { a: { o: 1 }, b: { o: 1 }, ar: { o: 1 } },
      },
      {
        c: "They share one lock file and one build folder",
        q: [
          "How many Cargo.lock files does the workspace have?",
          ["One", "One per member", "None"],
          0,
          "A single lock file keeps all members on the same dependency versions.",
        ],
        s: { s: { o: 1 } },
      },
      { ch: "Commands", c: "<code>-p</code> targets a member", s: { p: { o: 1 } } },
    ],
  });

  S("15.1", {
    title: "Box puts a value on the heap",
    actors: {
      code: {
        k: "code",
        x: 40,
        y: 30,
        lines: [
          K("enum") + " List { Cons(i32, Box&lt;List&gt;), Nil }",
          K("let") + " l = Cons(1, Box::new(Cons(2, Box::new(Nil))));",
        ],
        size: 22,
      },
      st: { k: "lbl", x: 60, y: 200, html: "stack" },
      hp: { k: "lbl", x: 400, y: 200, html: "heap" },
      a: { k: "box", x: 60, y: 240, html: "Cons(1, ptr)" },
      b: { k: "box", x: 400, y: 240, html: "Cons(2, ptr)" },
      c: { k: "box", x: 400, y: 380, html: "Nil" },
      a1: { k: "arrow", x: 250, y: 280, x2: 395, y2: 280 },
      a2: { k: "arrow", x: 520, y: 320, x2: 470, y2: 375 },
      n: {
        k: "text",
        x: 60,
        y: 500,
        w: 700,
        html: "Without Box, List would contain a List inside itself: infinite size. A Box is just a pointer, so the size is known.",
      },
    },
    steps: [
      { c: "A recursive type: a list item holds the rest of the list", s: { code: { o: 1, hi: 0 } } },
      {
        ch: "Box",
        c: "The rest is stored behind a Box, on the heap",
        s: { code: { hi: 1 }, st: { o: 1 }, hp: { o: 1 }, a: { o: 1 }, b: { o: 1 }, a1: { o: 1 } },
      },
      { c: "…all the way to Nil", s: { c: { o: 1 }, a2: { o: 1 } } },
      {
        ch: "Why",
        c: "A Box has a fixed size, which makes the recursion possible",
        q: [
          "Why can't List hold a List directly?",
          ["Its size would be infinite", "Enums can't be recursive", "It would be too slow"],
          0,
          "The compiler must know a type's size; a pointer has a known size.",
        ],
        s: { n: { o: 1 } },
      },
    ],
  });

  S("15.2", {
    title: "Deref follows the pointer; Drop cleans up",
    actors: {
      code: {
        k: "code",
        x: 40,
        y: 30,
        lines: [
          K("fn") + " hello(name: &str) {}",
          K("let") + ' b = Box::new(String::from("Ada"));',
          "hello(&b);",
        ],
        size: 25,
      },
      c1: { k: "chip", x: 40, y: 260, html: "&amp;Box&lt;String&gt;" },
      c2: { k: "chip", x: 380, y: 260, html: "&amp;String" },
      c3: { k: "chip", x: 640, y: 260, html: "&amp;str", cls: "lo" },
      a1: { k: "arrow", x: 330, y: 290, x2: 372, y2: 290 },
      a2: { k: "arrow", x: 590, y: 290, x2: 632, y2: 290 },
      dl: { k: "lbl", x: 60, y: 350, html: "deref coercion, done by the compiler" },
      dr: {
        k: "text",
        x: 60,
        y: 460,
        w: 700,
        html: "<code>impl Drop</code>: your <code>drop</code> runs when a value goes out of scope, last created first. <code>drop(x)</code> ends it early.",
      },
    },
    steps: [
      { c: "A function that wants <code>&str</code>, and a boxed String", s: { code: { o: 1, hi: 1 } } },
      {
        ch: "Deref",
        c: "Passing <code>&b</code> works: the compiler follows Deref step by step",
        s: { code: { hi: 2 }, c1: { o: 1 }, a1: { o: 1 }, c2: { o: 1 } },
      },
      { c: "…until it reaches the type the function needs", s: { a2: { o: 1 }, c3: { o: 1 }, dl: { o: 1 } } },
      {
        ch: "Drop",
        c: "Drop is the other half: cleanup code that runs automatically",
        q: [
          "Two values are created a then b in one scope. Which is dropped first?",
          ["b", "a", "Both at once"],
          0,
          "Values are dropped in reverse order of creation.",
        ],
        s: { dr: { o: 1 } },
      },
    ],
  });

  S("15.3", {
    title: "Rc counts its owners",
    actors: {
      code: {
        k: "code",
        x: 40,
        y: 30,
        lines: [
          K("let") + " a = Rc::new(5);",
          K("let") + " b = Rc::clone(&a);",
          "{ " + K("let") + " c = Rc::clone(&a); }",
          Cm("// c dropped here"),
        ],
        size: 25,
      },
      v: { k: "val", x: 340, y: 300, html: "5", w: 120, h: 80 },
      cnt: { k: "chip", x: 500, y: 306, html: "count 1" },
      ta: { k: "name", x: 100, y: 260, html: "a" },
      tb: { k: "name", x: 100, y: 340, html: "b" },
      tc: { k: "name", x: 100, y: 420, html: "c" },
      aa: { k: "arrow", x: 140, y: 280, x2: 335, y2: 320 },
      ab: { k: "arrow", x: 140, y: 360, x2: 335, y2: 340 },
      ac: { k: "arrow", x: 140, y: 440, x2: 335, y2: 360 },
      n: {
        k: "text",
        x: 60,
        y: 530,
        w: 700,
        html: "The value is freed when the count reaches 0. Read-only, single-threaded; Arc does the same across threads.",
      },
    },
    steps: [
      {
        c: "<code>Rc::new</code> puts a value on the heap with a count of 1",
        s: { code: { o: 1, hi: 0 }, v: { o: 1 }, cnt: { o: 1 }, ta: { o: 1 }, aa: { o: 1 } },
      },
      {
        ch: "clone",
        c: "<code>Rc::clone</code> adds an owner: no copy, just count + 1",
        s: { code: { hi: 1 }, tb: { o: 1 }, ab: { o: 1 }, cnt: { html: "count 2" } },
      },
      {
        c: "A third owner, for a moment",
        s: { code: { hi: 2 }, tc: { o: 1 }, ac: { o: 1 }, cnt: { html: "count 3" } },
      },
      {
        ch: "drop",
        c: "When c goes out of scope, the count goes down",
        q: [
          "What is the count after c's block?",
          ["2", "3", "0"],
          0,
          "Dropping one Rc decrements the count; a and b still own the value.",
        ],
        s: { code: { hi: 3 }, tc: { o: 0 }, ac: { o: 0 }, cnt: { html: "count 2" }, n: { o: 1 } },
      },
    ],
  });

  S("15.5", {
    title: "Weak breaks the cycle",
    actors: {
      p: { k: "box", x: 100, y: 120, html: "<small>parent</small>children: Rc" },
      c: { k: "box", x: 480, y: 120, html: "<small>child</small>parent: ?" },
      a1: { k: "arrow", x: 330, y: 150, x2: 475, y2: 150 },
      a2: { k: "arrow", x: 475, y: 200, x2: 330, y2: 200, cls: "bad" },
      a3: { k: "arrow", x: 475, y: 200, x2: 330, y2: 200, cls: "lo" },
      bad: {
        k: "text",
        x: 60,
        y: 300,
        w: 700,
        html: "Rc both ways: each keeps the other's count above 0, so neither is ever freed (a leak)",
      },
      ok: {
        k: "text",
        x: 60,
        y: 300,
        w: 700,
        html: "The back-reference is Weak: it doesn't own. <code>upgrade()</code> gives Some while the parent is alive, None after",
      },
      r: { k: "card", x: 40, y: 480, html: "Owners hold Rc; back-references hold Weak." },
    },
    steps: [
      { c: "A parent owns its children with Rc", s: { p: { o: 1 }, c: { o: 1 }, a1: { o: 1 } } },
      {
        ch: "The cycle",
        c: "If the child also owns the parent with Rc…",
        s: { a2: { o: 1 }, c: { html: "<small>child</small>parent: Rc" } },
      },
      { c: "…the counts never reach zero", s: { bad: { o: 1 } } },
      {
        ch: "Weak",
        c: "Make the back-reference Weak",
        q: [
          "What does <code>upgrade()</code> return after the parent is dropped?",
          ["None", "The parent", "A panic"],
          0,
          "A Weak doesn't keep the value alive, so it can find it gone.",
        ],
        s: {
          a2: { o: 0 },
          a3: { o: 1 },
          c: { html: "<small>child</small>parent: Weak" },
          bad: { o: 0 },
          ok: { o: 1 },
        },
      },
      { c: "The rule of thumb", s: { r: { o: 1 } } },
    ],
  });

  S("16.1", {
    title: "spawn starts a thread; join waits for it",
    actors: {
      code: {
        k: "code",
        x: 40,
        y: 30,
        lines: [
          K("let") + " v = vec![1, 2, 3];",
          K("let") + " h = thread::spawn(" + K("move") + " || v.len());",
          'println!("{}", h.join().unwrap());',
        ],
        size: 25,
      },
      m: { k: "lbl", x: 60, y: 240, html: "main thread" },
      ml: { k: "box", x: 60, y: 280, w: 680, html: "&nbsp;" },
      t: { k: "lbl", x: 200, y: 380, html: "spawned thread" },
      tl: { k: "box", x: 200, y: 420, w: 300, html: "v.len() → 3", cls: "lo" },
      mv: {
        k: "text",
        x: 60,
        y: 530,
        w: 700,
        html: C("move") + ": the thread owns v, so main can't use or free it while the thread runs",
      },
    },
    steps: [
      { c: "The main thread starts", s: { code: { o: 1, hi: 0 }, m: { o: 1 }, ml: { o: 1 } } },
      {
        ch: "spawn",
        c: "<code>spawn</code> runs the closure on a new thread, at the same time",
        s: { code: { hi: 1 }, t: { o: 1 }, tl: { o: 1 } },
      },
      {
        c: "<code>move</code> hands v to the thread",
        q: [
          "Why is <code>move</code> needed here?",
          ["The thread might outlive v's scope", "Threads can't read numbers", "It makes it faster"],
          0,
          "Without move the closure would borrow v, and the compiler can't prove main keeps v alive long enough.",
        ],
        s: { mv: { o: 1 } },
      },
      {
        ch: "join",
        c: "<code>join</code> waits for it and hands back its result",
        s: { code: { hi: 2 }, ml: { html: "… waits at join → prints 3" } },
      },
    ],
  });

  S("16.3", {
    title: "Arc<Mutex<T>>: shared, one at a time",
    actors: {
      v: { k: "box", x: 300, y: 80, w: 200, html: "<small>Mutex</small>count = 0" },
      t1: { k: "box", x: 60, y: 300, html: "thread 1" },
      t2: { k: "box", x: 300, y: 300, html: "thread 2" },
      t3: { k: "box", x: 540, y: 300, html: "thread 3" },
      a1: { k: "arrow", x: 120, y: 295, x2: 320, y2: 170 },
      w: { k: "lbl", x: 300, y: 400, html: "lock() waits its turn" },
      g: {
        k: "text",
        x: 60,
        y: 480,
        w: 700,
        html: "<code>lock()</code> returns a guard; the lock is released when the guard is dropped",
      },
      arc: {
        k: "text",
        x: 60,
        y: 580,
        w: 700,
        html: "Arc: an Rc that works across threads, so all three can own the Mutex",
      },
    },
    steps: [
      {
        c: "One counter, three threads that want to change it",
        s: { v: { o: 1 }, t1: { o: 1 }, t2: { o: 1 }, t3: { o: 1 }, arc: { o: 1 } },
      },
      {
        ch: "lock",
        c: "Thread 1 locks it and adds 1",
        s: { a1: { o: 1 }, v: { html: "<small>Mutex (locked)</small>count = 1", cls: "lo" }, w: { o: 1 } },
      },
      {
        c: "The others wait until the guard is dropped",
        q: [
          "What happens if thread 2 calls lock() now?",
          ["It waits", "It reads 0", "It panics"],
          0,
          "A Mutex lets only one thread in at a time.",
        ],
        s: { g: { o: 1 } },
      },
      {
        c: "Then each takes its turn: the result is always 3",
        s: { a1: { o: 0 }, v: { html: "<small>Mutex</small>count = 3", cls: "" }, w: { o: 0 } },
      },
    ],
  });

  S("16.4", {
    title: "Send and Sync: what may cross threads",
    actors: {
      a: { k: "box", x: 60, y: 80, w: 320, html: "<small>Send</small>can be moved to another thread" },
      b: { k: "box", x: 420, y: 80, w: 320, html: "<small>Sync</small>can be shared by reference" },
      ok: {
        k: "text",
        x: 60,
        y: 260,
        w: 700,
        html: '<b class="an-ok">thread-safe:</b> i32, String, Vec, Arc, Mutex',
      },
      no: {
        k: "text",
        x: 60,
        y: 340,
        w: 700,
        html: '<b class="an-no">not:</b> Rc, RefCell (their counters aren\'t atomic)',
      },
      st: {
        k: "err",
        x: 40,
        y: 450,
        html: "error: `Rc<i32>` cannot be sent between threads safely".replace(/</g, "&lt;"),
      },
    },
    steps: [
      {
        c: "Two marker traits, filled in automatically from a type's fields",
        s: { a: { o: 1 }, b: { o: 1 } },
      },
      { ch: "Safe types", c: "Most types are Send and Sync", s: { ok: { o: 1 } } },
      {
        ch: "Not safe",
        c: "Rc and RefCell are not",
        q: [
          "What happens if you move an Rc into thread::spawn?",
          ["It doesn't compile", "It works", "It panics at run time"],
          0,
          "spawn requires Send, so the data race is caught at compile time.",
        ],
        s: { no: { o: 1 } },
      },
      { c: "The compiler stops it before it can race", s: { st: { o: 1 } } },
    ],
  });

  S("17.1", {
    title: "A future does nothing until awaited",
    actors: {
      code: {
        k: "code",
        x: 40,
        y: 30,
        lines: [
          K("async fn") + " page_title(url: &str) -> String { … }",
          K("let") + ' f = page_title("a.com");',
          K("let") + " t = f.await;",
        ],
        size: 24,
      },
      f: { k: "box", x: 60, y: 260, html: "<small>future f</small>not started" },
      r: {
        k: "text",
        x: 60,
        y: 400,
        w: 700,
        html: "While it waits for the network, the runtime (Tokio) runs other tasks on the same thread",
      },
      d: { k: "val", x: 60, y: 520, html: '"Example"', w: 220, h: 80 },
    },
    steps: [
      { c: "An async function returns a future", s: { code: { o: 1, hi: 0 } } },
      {
        ch: "Lazy",
        c: "Calling it only creates the future: nothing runs yet",
        q: [
          "Does calling <code>page_title(...)</code> fetch the page?",
          ["No, not until .await", "Yes, at once", "Yes, on a new thread"],
          0,
          "Futures are lazy; await (driven by a runtime) runs them.",
        ],
        s: { code: { hi: 1 }, f: { o: 1 } },
      },
      {
        ch: "await",
        c: "<code>.await</code> runs it, pausing this task while it waits",
        s: { code: { hi: 2 }, f: { html: "<small>future f</small>running…", cls: "lo" }, r: { o: 1 } },
      },
      { c: "…and gives the result", s: { f: { html: "<small>future f</small>done", cls: "" }, d: { o: 1 } } },
    ],
  });

  S("17.2", {
    title: "join! waits for both at once",
    actors: {
      s1: { k: "lbl", x: 60, y: 40, html: "one after the other: a.await; b.await;" },
      a: { k: "box", x: 60, y: 80, w: 300, html: "a: 2 s" },
      b: { k: "box", x: 370, y: 80, w: 300, html: "b: 2 s" },
      t1: { k: "text", x: 680, y: 90, html: "4 s" },
      s2: { k: "lbl", x: 60, y: 240, html: "join!(a, b)" },
      a2: { k: "box", x: 60, y: 280, w: 300, html: "a: 2 s" },
      b2: { k: "box", x: 60, y: 360, w: 300, html: "b: 2 s" },
      t2: { k: "text", x: 380, y: 330, html: "≈ 2 s", cls: "an-b" },
      sp: {
        k: "text",
        x: 60,
        y: 500,
        w: 700,
        html:
          C("tokio::spawn(async move { … })") +
          " starts an independent task; await its handle for the result",
      },
    },
    steps: [
      {
        ch: "Sequential",
        c: "Awaiting one after the other adds the times",
        s: { s1: { o: 1 }, a: { o: 1 }, b: { o: 1 }, t1: { o: 1 } },
      },
      {
        ch: "join!",
        c: "<code>join!</code> runs them concurrently",
        q: [
          "Two 2-second waits under join!. Roughly how long in total?",
          ["2 s", "4 s", "1 s"],
          0,
          "Concurrent waits overlap, so the total is about the slowest one.",
        ],
        s: { s2: { o: 1 }, a2: { o: 1 }, b2: { o: 1 }, t2: { o: 1 } },
      },
      {
        ch: "spawn",
        c: "<code>spawn</code> makes separate tasks that run on their own",
        s: { sp: { o: 1 } },
      },
    ],
  });

  S("17.3", {
    title: "Many futures: all of them, or the first",
    actors: {
      ja: {
        k: "box",
        x: 60,
        y: 60,
        w: 680,
        html: "<small>join_all(futures)</small>waits for every one; results keep the input order",
      },
      se: {
        k: "box",
        x: 60,
        y: 200,
        w: 680,
        html: "<small>select!</small>takes the first to finish and cancels the rest",
        cls: "lo",
      },
      to: {
        k: "box",
        x: 60,
        y: 340,
        w: 680,
        html: "<small>timeout(Duration::from_secs(1), f)</small>Err(Elapsed) if f is too slow",
      },
      n: {
        k: "text",
        x: 60,
        y: 480,
        w: 700,
        html: "A JoinSet hands back spawned tasks' results as each one finishes",
      },
    },
    steps: [
      { ch: "All", c: "<code>join_all</code> for a whole list", s: { ja: { o: 1 } } },
      {
        ch: "First",
        c: "<code>select!</code> races them",
        q: [
          "What happens to the losers in select!?",
          ["They are cancelled", "They keep running", "They panic"],
          0,
          "Dropping an unfinished future cancels it.",
        ],
        s: { se: { o: 1 } },
      },
      {
        ch: "Timeout",
        c: "<code>timeout</code> puts a limit on any future",
        s: { to: { o: 1 }, n: { o: 1 } },
      },
    ],
  });

  S("17.4", {
    title: "A stream is an async iterator",
    actors: {
      it: { k: "row", x: 60, y: 80, cells: ["1", "2", "3"] },
      il: { k: "lbl", x: 300, y: 102, html: "iterator: next() now" },
      st: { k: "row", x: 60, y: 220, cells: ["1", "…", "2", "…", "3"] },
      sl: { k: "lbl", x: 440, y: 242, html: "stream: next().await" },
      code: {
        k: "code",
        x: 40,
        y: 340,
        lines: [K("while let") + " Some(msg) = stream.next().await {", '    println!("{msg}");', "}"],
        size: 24,
      },
      p: {
        k: "text",
        x: 60,
        y: 520,
        w: 700,
        html: "Underneath, a future is polled: Pending (try later) or Ready(value)",
      },
    },
    steps: [
      { c: "An iterator hands out values straight away", s: { it: { o: 1 }, il: { o: 1 } } },
      { ch: "Stream", c: "A stream hands them out over time", s: { st: { o: 1 }, sl: { o: 1 } } },
      {
        c: "Loop over it with <code>while let</code> and <code>.await</code>",
        q: [
          "When does the loop end?",
          ["When next() gives None", "After a timeout", "Never"],
          0,
          "Like an iterator, a stream signals its end with None.",
        ],
        s: { code: { o: 1, hi: 0 } },
      },
      { ch: "Polling", c: "What await really does", s: { p: { o: 1 } } },
    ],
  });

  S("18.1", {
    title: "Objects without inheritance",
    actors: {
      e: {
        k: "box",
        x: 60,
        y: 60,
        w: 680,
        html: "<small>encapsulation</small>private fields + methods: AveragedCollection keeps its average correct",
      },
      r: {
        k: "box",
        x: 60,
        y: 200,
        w: 680,
        html: "<small>code reuse</small>trait default methods instead of a parent class",
      },
      p: {
        k: "box",
        x: 60,
        y: 340,
        w: 680,
        html: "<small>polymorphism</small>generics and trait objects",
        cls: "lo",
      },
      n: { k: "card", x: 40, y: 500, html: "Compose small types instead of building class trees." },
    },
    steps: [
      { c: "Rust has objects: data plus behaviour", s: { e: { o: 1 } } },
      {
        ch: "Reuse",
        c: "No inheritance; shared code lives in traits",
        q: [
          "How does Rust share method code between types?",
          ["Trait default methods", "class inheritance", "It can't"],
          0,
          "Default methods in a trait give every implementor the same code.",
        ],
        s: { r: { o: 1 } },
      },
      { ch: "Polymorphism", c: "Many types behind one interface", s: { p: { o: 1 }, n: { o: 1 } } },
    ],
  });

  S("18.2", {
    title: "dyn Trait: one list, many types",
    actors: {
      code: {
        k: "code",
        x: 40,
        y: 30,
        lines: [
          K("let") + " shapes: Vec&lt;Box&lt;" + K("dyn") + " Draw&gt;&gt; =",
          "    vec![Box::new(Button), Box::new(Slider)];",
          K("for") + " s " + K("in") + " &shapes { s.draw(); }",
        ],
        size: 22,
      },
      b: { k: "box", x: 60, y: 240, html: "<small>Box</small>Button" },
      s: { k: "box", x: 300, y: 240, html: "<small>Box</small>Slider" },
      vt: { k: "box", x: 540, y: 240, w: 220, html: "<small>vtable</small>draw → …", cls: "lo" },
      n: {
        k: "text",
        x: 60,
        y: 420,
        w: 700,
        html: "Each call looks up the right draw at run time (dynamic dispatch). Generics pick it at compile time instead.",
      },
    },
    steps: [
      {
        c: "A Vec of different types, all behind <code>Box&lt;dyn Draw&gt;</code>",
        s: { code: { o: 1, hi: 0 }, b: { o: 1 }, s: { o: 1 } },
      },
      { ch: "vtable", c: "Each box carries a pointer to a table of its type's methods", s: { vt: { o: 1 } } },
      {
        ch: "Dispatch",
        c: "<code>s.draw()</code> goes through that table",
        q: [
          "When is the right draw chosen?",
          ["At run time", "At compile time", "When the Vec is created"],
          0,
          "Trait objects use dynamic dispatch; generics are resolved at compile time.",
        ],
        s: { code: { hi: 2 }, n: { o: 1 } },
      },
    ],
  });

  S("18.3", {
    title: "States as types: invalid calls don't compile",
    actors: {
      d: { k: "box", x: 30, y: 80, w: 250, html: "<small>DraftPost</small>add_text<br>request_review" },
      p: { k: "box", x: 320, y: 80, w: 200, html: "<small>PendingPost</small>approve" },
      o: { k: "box", x: 560, y: 80, w: 200, html: "<small>Post</small>content", cls: "lo" },
      a1: { k: "arrow", x: 284, y: 120, x2: 316, y2: 120 },
      a2: { k: "arrow", x: 524, y: 120, x2: 556, y2: 120 },
      e: {
        k: "err",
        x: 40,
        y: 280,
        html: "draft.content()<br>error: no method named `content` found for `DraftPost`",
      },
      n: {
        k: "text",
        x: 60,
        y: 440,
        w: 700,
        html: "Each transition consumes the old value and returns the next type",
      },
    },
    steps: [
      {
        c: "Each state is its own type, with only the methods that make sense",
        s: { d: { o: 1 }, p: { o: 1 }, o: { o: 1 } },
      },
      {
        ch: "Transitions",
        c: "Moving on returns the next type",
        s: { a1: { o: 1 }, a2: { o: 1 }, n: { o: 1 } },
      },
      {
        ch: "Errors early",
        c: "Asking a draft for its content is a compile error",
        q: [
          "When is <code>draft.content()</code> caught?",
          ["At compile time", "At run time", "Never"],
          0,
          "DraftPost has no content method, so the mistake can't compile.",
        ],
        s: { e: { o: 1 } },
      },
    ],
  });

  S("19.1", {
    title: "Refutable or irrefutable",
    actors: {
      i: {
        k: "box",
        x: 60,
        y: 60,
        w: 680,
        html: "<small>irrefutable: always matches</small>let (x, y) = (1, 2);",
      },
      r: { k: "box", x: 60, y: 200, w: 680, html: "<small>refutable: can fail</small>Some(x)", cls: "lo" },
      bad: {
        k: "err",
        x: 40,
        y: 340,
        html: "let Some(x) = maybe;<br>error: refutable pattern in local binding",
      },
      ok: {
        k: "text",
        x: 60,
        y: 480,
        w: 700,
        html:
          "Use it where failure has somewhere to go: " +
          C("if let") +
          ", " +
          C("let … else") +
          ", " +
          C("match"),
      },
    },
    steps: [
      { c: "<code>let</code> needs a pattern that can't fail", s: { i: { o: 1 } } },
      { ch: "Refutable", c: "<code>Some(x)</code> fails when the value is None", s: { r: { o: 1 } } },
      {
        c: "So plain <code>let Some(x) = …</code> is refused",
        q: [
          "What can you write instead?",
          ["let Some(x) = maybe else { return; };", "let x = Some(maybe);", "Nothing"],
          0,
          "let…else gives the failing case somewhere to go.",
        ],
        s: { bad: { o: 1 } },
      },
      { c: "Refutable patterns belong in places with a failure branch", s: { ok: { o: 1 } } },
    ],
  });

  S("19.2", {
    title: "Destructuring, guards and @",
    actors: {
      code: {
        k: "code",
        x: 40,
        y: 30,
        lines: [
          K("match") + " p {",
          "    Point { x: 0, y } => …,",
          "    Point { x, y: 0 } " + K("if") + " x > 5 => …,",
          "    Point { x: n @ 1..=5, .. } => …,",
          "    _ => …,",
          "}",
        ],
        size: 24,
      },
      v: { k: "chip", x: 60, y: 360, html: "Point { x: 3, y: 0 }" },
      r1: { k: "text", x: 60, y: 440, w: 700, html: "arm 2: y is 0, but the guard x > 5 is false → skip" },
      r2: { k: "text", x: 60, y: 560, w: 700, html: "arm 3: x is in 1..=5 → match, and <code>n</code> = 3" },
    },
    steps: [
      { c: "Patterns can take a struct apart field by field", s: { code: { o: 1, hi: 1 }, v: { o: 1 } } },
      { ch: "Guards", c: "A guard adds a condition after the pattern", s: { code: { hi: 2 }, r1: { o: 1 } } },
      {
        ch: "@",
        c: "<code>n @ 1..=5</code> tests a range and keeps the value",
        q: [
          "Which arm matches Point { x: 3, y: 0 }?",
          ["Arm 3", "Arm 2", "The _ arm"],
          0,
          "The guard in arm 2 fails, and 3 is in the range of arm 3.",
        ],
        s: { code: { hi: 3 }, r2: { o: 1 } },
      },
    ],
  });

  S("19.3", {
    title: "Slice patterns match the shape",
    actors: {
      code: {
        k: "code",
        x: 40,
        y: 30,
        lines: [
          K("match") + " words {",
          '    [] => "nothing",',
          '    [one] => "one word",',
          '    [first, .., last] => "from first to last",',
          "}",
        ],
        size: 24,
      },
      a: { k: "row", x: 60, y: 340, cells: ["go", "to", "bed"] },
      f: { k: "text", x: 320, y: 352, html: "first = go, last = bed" },
      m: {
        k: "text",
        x: 60,
        y: 460,
        w: 700,
        html:
          C("matches!(c, 'a'..='z')") +
          " gives true or false; let chains: " +
          C("if let Some(x) = a && x > 0"),
      },
    },
    steps: [
      { c: "Patterns can describe a slice's length and ends", s: { code: { o: 1, hi: 1 } } },
      { c: "A three-word slice skips the empty and one-word arms…", s: { a: { o: 1 }, code: { hi: 2 } } },
      {
        c: "…and matches <code>[first, .., last]</code>",
        q: [
          "What does <code>..</code> match in [first, .., last]?",
          ["Any number of middle items", "Exactly one item", "Nothing"],
          0,
          ".. stands for zero or more items in the middle.",
        ],
        s: { code: { hi: 3 }, a: { hot: [0, 2] }, f: { o: 1 } },
      },
      { c: "Two related shortcuts", s: { m: { o: 1 } } },
    ],
  });

  S("20.1", {
    title: "unsafe: you promise what the compiler can't check",
    actors: {
      code: {
        k: "code",
        x: 40,
        y: 30,
        lines: [
          K("let") + " x = 5;",
          K("let") + " p = &x " + K("as") + " *" + K("const") + " i32;",
          K("unsafe") + ' { println!("{}", *p); }',
        ],
        size: 25,
      },
      l: {
        k: "text",
        x: 60,
        y: 260,
        w: 700,
        html: "Making a raw pointer is safe; <b>dereferencing</b> it needs <code>unsafe</code>",
      },
      s: {
        k: "box",
        x: 60,
        y: 380,
        w: 680,
        html: "<small>unsafe allows 5 things</small>raw pointers · unsafe functions · mutable statics · unsafe traits · union fields",
      },
      w: {
        k: "text",
        x: 60,
        y: 520,
        w: 700,
        html: "The borrow checker still works inside. Keep unsafe blocks small, wrapped in a safe API, with a SAFETY comment.",
      },
    },
    steps: [
      { c: "A raw pointer to x", s: { code: { o: 1, hi: 1 }, l: { o: 1 } } },
      {
        ch: "unsafe",
        c: "Reading through it is your responsibility",
        q: [
          "Does unsafe turn off the borrow checker?",
          ["No", "Yes", "Only for raw pointers"],
          0,
          "unsafe only unlocks five extra abilities; all other checks still apply.",
        ],
        s: { code: { hi: 2 }, s: { o: 1 } },
      },
      { c: "Use it sparingly", s: { w: { o: 1 } } },
    ],
  });

  S("20.2", {
    title: "Operator overloading with std::ops",
    actors: {
      code: {
        k: "code",
        x: 40,
        y: 30,
        lines: [
          K("impl") + " Add " + K("for") + " Point {",
          "    " + K("type") + " Output = Point;",
          "    " + K("fn") + " add(" + K("self") + ", o: Point) -> Point { … }",
          "}",
          "p1 + p2",
        ],
        size: 24,
      },
      t: { k: "text", x: 60, y: 330, html: C("p1 + p2") + " &nbsp;→&nbsp; " + C("p1.add(p2)") },
      at: {
        k: "text",
        x: 60,
        y: 430,
        w: 700,
        html: C("type Output") + " is an associated type: one per implementation",
      },
    },
    steps: [
      { c: "Implement the Add trait for your type", s: { code: { o: 1, hi: 0 } } },
      { ch: "Output", c: "The associated type says what + produces", s: { code: { hi: 1 }, at: { o: 1 } } },
      {
        ch: "+",
        c: "Now <code>+</code> calls your add method",
        q: [
          "What does <code>p1 + p2</code> call?",
          ["Add::add(p1, p2)", "Point::new", "Nothing: + only works on numbers"],
          0,
          "Operators are traits in std::ops; + is Add::add.",
        ],
        s: { code: { hi: 4 }, t: { o: 1 } },
      },
    ],
  });

  S("20.3", {
    title: "Aliases, the never type and function pointers",
    actors: {
      a: {
        k: "text",
        x: 60,
        y: 60,
        w: 700,
        html: C("type Km = i32;") + " a new name, not a new type: Km and i32 mix freely",
      },
      n: {
        k: "text",
        x: 60,
        y: 180,
        w: 700,
        html:
          C("let n: u32 = match s.parse() { Ok(n) => n, Err(_) => continue };") +
          " — continue has type <b>!</b>, which fits anywhere",
      },
      f: {
        k: "text",
        x: 60,
        y: 330,
        w: 700,
        html: C("fn twice(f: fn(i32) -> i32, x: i32)") + " takes a plain function",
      },
      d: {
        k: "text",
        x: 60,
        y: 440,
        w: 700,
        html: "Dynamically sized types like <code>str</code> always live behind a pointer: <code>&str</code>, <code>Box&lt;str&gt;</code>",
      },
    },
    steps: [
      { ch: "Aliases", c: "A type alias renames a type", s: { a: { o: 1 } } },
      {
        ch: "!",
        c: "Expressions that never finish have type <code>!</code>",
        q: [
          "Why can the Err arm be <code>continue</code> when the other arm gives a u32?",
          ["continue has type !, which fits any type", "continue returns 0", "match ignores that arm"],
          0,
          "Code after ! can't run, so ! can stand in for u32.",
        ],
        s: { n: { o: 1 } },
      },
      { ch: "fn pointers", c: "Functions can be passed as values", s: { f: { o: 1 }, d: { o: 1 } } },
    ],
  });

  S("20.4", {
    title: "macro_rules! matches syntax and repeats it",
    actors: {
      code: {
        k: "code",
        x: 40,
        y: 30,
        lines: [
          K("macro_rules!") + " my_vec {",
          "    ( $( $x:expr ),* ) => {{",
          "        " + K("let mut") + " v = Vec::new();",
          "        $( v.push($x); )*",
          "        v",
          "    }};",
          "}",
        ],
        size: 23,
      },
      call: { k: "text", x: 60, y: 380, html: C("my_vec![1, 2, 3]") },
      exp: {
        k: "text",
        x: 60,
        y: 460,
        w: 700,
        html: "expands to three " + C("v.push(…)") + " lines, one per matched " + C("$x"),
      },
    },
    steps: [
      { c: "A macro is a pattern over Rust syntax", s: { code: { o: 1, hi: 0 } } },
      {
        ch: "Matching",
        c: "<code>$( $x:expr ),*</code> matches any number of comma-separated expressions",
        s: { code: { hi: 1 }, call: { o: 1 } },
      },
      {
        ch: "Repeating",
        c: "<code>$( … )*</code> repeats its body for each match",
        q: [
          "How many push calls does <code>my_vec![1, 2, 3]</code> produce?",
          ["3", "1", "0"],
          0,
          "The repetition runs once per matched expression.",
        ],
        s: { code: { hi: 3 }, exp: { o: 1 } },
      },
    ],
  });

  S("21.1", {
    title: "Read the request line, send a response",
    actors: {
      rq: {
        k: "box",
        x: 60,
        y: 60,
        w: 680,
        html: "<small>request</small>GET / HTTP/1.1<br>Host: 127.0.0.1:7878",
      },
      rt: {
        k: "text",
        x: 60,
        y: 230,
        w: 700,
        html: "Match on the first line: " + C('"GET / HTTP/1.1"') + " → hello.html, anything else → 404.html",
      },
      rs: {
        k: "box",
        x: 60,
        y: 340,
        w: 680,
        html: "<small>response</small>HTTP/1.1 200 OK<br>Content-Length: 120<br><br>&lt;html&gt;…",
        cls: "lo",
      },
      n: {
        k: "text",
        x: 60,
        y: 560,
        w: 700,
        html: "One connection at a time: a slow request blocks everyone (next lesson)",
      },
    },
    steps: [
      { c: "A browser sends lines of text; the first says what it wants", s: { rq: { o: 1 } } },
      { ch: "Route", c: "Read the request line and choose a page", s: { rt: { o: 1 } } },
      {
        ch: "Respond",
        c: "Write a status line, headers, a blank line, then the body",
        q: [
          "What separates the headers from the body?",
          ["A blank line", "A comma", "Nothing"],
          0,
          "HTTP ends the headers with an empty line (\\r\\n\\r\\n).",
        ],
        s: { rs: { o: 1 } },
      },
      { c: "The weakness of a single thread", s: { n: { o: 1 } } },
    ],
  });

  S("21.2", {
    title: "A thread pool: workers take jobs from a channel",
    actors: {
      q: { k: "row", x: 60, y: 80, cells: ["job", "job", "job"] },
      ql: { k: "lbl", x: 60, y: 50, html: "channel of Box&lt;dyn FnOnce() + Send&gt;" },
      w1: { k: "box", x: 60, y: 260, html: "worker 0" },
      w2: { k: "box", x: 300, y: 260, html: "worker 1" },
      w3: { k: "box", x: 540, y: 260, html: "worker 2" },
      m: {
        k: "text",
        x: 60,
        y: 390,
        w: 700,
        html: "Workers share the receiver as " + C("Arc<Mutex<Receiver<Job>>>").replace(/</g, "&lt;"),
      },
      l: {
        k: "text",
        x: 60,
        y: 540,
        w: 700,
        html: "Take a job with the lock held, then release the lock <b>before</b> running it",
      },
    },
    steps: [
      { c: "A fixed number of worker threads", s: { w1: { o: 1 }, w2: { o: 1 }, w3: { o: 1 } } },
      { ch: "Jobs", c: "Requests become jobs sent down a channel", s: { q: { o: 1 }, ql: { o: 1 } } },
      {
        ch: "Sharing",
        c: "All workers pull from the same receiver",
        s: { m: { o: 1 }, q: { cells: ["job", "job"] }, w1: { cls: "lo" } },
      },
      {
        c: "Hold the lock only while taking the job",
        q: [
          "Why release the lock before running the job?",
          ["So other workers can take jobs meanwhile", "Jobs can't run while locked", "To save memory"],
          0,
          "Holding the lock during the job would make the workers take turns, one at a time.",
        ],
        s: { l: { o: 1 }, q: { cells: ["job"] }, w2: { cls: "lo" } },
      },
    ],
  });

  S("21.3", {
    title: "Graceful shutdown in Drop",
    actors: {
      s1: { k: "box", x: 60, y: 60, w: 680, html: "<small>1</small>drop the sender: the channel closes" },
      s2: {
        k: "box",
        x: 60,
        y: 180,
        w: 680,
        html: "<small>2</small>each worker finishes its job, sees recv() fail, and exits its loop",
      },
      s3: { k: "box", x: 60, y: 300, w: 680, html: "<small>3</small>join every worker thread", cls: "lo" },
      t: {
        k: "text",
        x: 60,
        y: 440,
        w: 700,
        html:
          C("worker.thread.take()") +
          " moves the JoinHandle out of an Option so it can be joined inside drop",
      },
    },
    steps: [
      { c: "When the pool is dropped, first close the channel", s: { s1: { o: 1 } } },
      { ch: "Finish", c: "Workers finish what they are doing, then stop", s: { s2: { o: 1 } } },
      {
        ch: "Join",
        c: "Then wait for every thread",
        q: [
          "Why close the channel before joining?",
          [
            "Otherwise workers wait for jobs forever and join never returns",
            "Joining closes it anyway",
            "It doesn't matter",
          ],
          0,
          "A worker only leaves its loop once recv() fails, which needs the sender gone.",
        ],
        s: { s3: { o: 1 } },
      },
      { c: "Option and take() make the move possible", s: { t: { o: 1 } } },
    ],
  });
})();
