/* Rust course: richer animations for the hardest Track 2 topics (replace their card versions). */
(function () {
  var K = function (s) {
    return '<span class="k">' + s + "</span>";
  };
  var C = function (s) {
    return "<code>" + s + "</code>";
  };
  var S = ANIM.story;

  S("A3.1", {
    title: "A move copies the header, not the heap data",
    actors: {
      code: {
        k: "code",
        x: 40,
        y: 30,
        lines: [K("let") + ' a = String::from("hello");', K("let") + " b = a;"],
        size: 26,
      },
      sl: { k: "lbl", x: 60, y: 190, html: "stack" },
      hl: { k: "lbl", x: 440, y: 190, html: "heap" },
      ha: { k: "box", x: 60, y: 230, w: 330, html: "<small>a: String header</small>ptr · len 5 · cap 5" },
      hb: { k: "box", x: 60, y: 400, w: 330, html: "<small>b: String header</small>ptr · len 5 · cap 5" },
      buf: { k: "row", x: 420, y: 260, cells: ["h", "e", "l", "l", "o"] },
      p1: { k: "arrow", x: 330, y: 270, x2: 412, y2: 285 },
      p2: { k: "arrow", x: 330, y: 440, x2: 412, y2: 305 },
      gone: {
        k: "text",
        x: 60,
        y: 560,
        w: 720,
        html: "a is no longer usable, so the buffer is freed exactly once, when b goes out of scope",
      },
    },
    steps: [
      {
        c: "A String is a 24-byte header on the stack, pointing at bytes on the heap",
        s: { code: { o: 1, hi: 0 }, sl: { o: 1 }, hl: { o: 1 }, ha: { o: 1 }, buf: { o: 1 }, p1: { o: 1 } },
      },
      {
        ch: "The move",
        c: "<code>let b = a;</code> copies the header…",
        s: { code: { hi: 1 }, hb: { o: 1 }, p2: { o: 1 } },
      },
      {
        c: "…and the heap bytes stay where they are",
        q: [
          "How many bytes does this move copy?",
          ["24 (the header)", "5 (the text)", "29"],
          0,
          "Pointer, length and capacity: three 8-byte numbers.",
        ],
        s: { buf: { hot: [0, 1, 2, 3, 4] } },
      },
      {
        ch: "Invalidated",
        c: "Now a is invalid, so the bytes can't be freed twice",
        s: {
          ha: { cls: "dim", html: "<small>a: moved</small>can't be used" },
          p1: { o: 0 },
          gone: { o: 1 },
          buf: { hot: null },
        },
      },
    ],
  });

  S("A3.3", {
    title: "Two lifetimes: the word outlives the parser",
    actors: {
      code: {
        k: "code",
        x: 40,
        y: 30,
        lines: [
          K("struct") + " Parser&lt;'src&gt; { text: &'src str, pos: usize }",
          K("fn") + " next_word(&" + K("mut self") + ") -> &'src str",
        ],
        size: 22,
      },
      txt: {
        k: "box",
        x: 40,
        y: 200,
        w: 720,
        html: '<small>text, lives for \'src</small>"hello brave new world"',
        cls: "lo",
      },
      par: { k: "box", x: 40, y: 360, w: 300, html: "<small>parser (borrows text)</small>pos: 0" },
      w: { k: "chip", x: 450, y: 370, html: '"hello"' },
      wl: { k: "arrow", x: 520, y: 365, x2: 300, y2: 290 },
      drop: {
        k: "text",
        x: 40,
        y: 500,
        w: 720,
        html: "The parser is dropped… but the word is still valid: it borrows the text ('src), not the parser",
      },
    },
    steps: [
      { c: "The text lives for 'src", s: { code: { o: 1, hi: 0 }, txt: { o: 1 } } },
      { ch: "Parser", c: "A parser borrows it", s: { par: { o: 1 } } },
      {
        ch: "The word",
        c: "<code>next_word</code> returns a slice tagged 'src: it points into the text",
        s: {
          code: { hi: 1 },
          w: { o: 1 },
          wl: { o: 1 },
          par: { html: "<small>parser (borrows text)</small>pos: 6" },
        },
      },
      {
        ch: "Outliving",
        c: "So the word can outlive the parser",
        q: [
          "Is the word still usable after the parser is dropped?",
          ["Yes, it borrows the text", "No", "Only if cloned"],
          0,
          "The return type ties the word to 'src, the text's lifetime, not to &mut self.",
        ],
        s: { par: { o: 0.25 }, drop: { o: 1 } },
      },
    ],
  });

  S("A7.2", {
    title: "Atomic counter vs a data race",
    actors: {
      v: { k: "val", x: 330, y: 50, html: "0", w: 140, h: 90 },
      t1: { k: "box", x: 40, y: 240, w: 300, html: "<small>thread 1</small>read 0 … write 1" },
      t2: { k: "box", x: 460, y: 240, w: 300, html: "<small>thread 2</small>read 0 … write 1" },
      bad: {
        k: "text",
        x: 40,
        y: 390,
        w: 720,
        html: "Plain read-then-write: both read 0, both write 1. One increment is lost.",
      },
      ok: {
        k: "text",
        x: 40,
        y: 390,
        w: 720,
        html: C("fetch_add(1, Relaxed)") + " is one indivisible step: no increment is ever lost",
      },
      rule: { k: "card", x: 40, y: 540, html: "Relaxed for counters; Acquire/Release to publish data." },
    },
    steps: [
      { c: "Two threads each add 1 to a shared counter", s: { v: { o: 1 }, t1: { o: 1 }, t2: { o: 1 } } },
      {
        ch: "The race",
        c: "If reading and writing are separate steps, they can interleave",
        q: [
          "Both threads read 0, then both write 1. What's the final value?",
          ["1", "2", "0"],
          0,
          "Each wrote 1 based on the same stale read: a lost update.",
        ],
        s: { bad: { o: 1 } },
      },
      { c: "…and an update is lost", s: { v: { html: "1" } } },
      {
        ch: "Atomic",
        c: "An atomic add reads and writes as one step",
        s: {
          bad: { o: 0 },
          ok: { o: 1 },
          v: { html: "2" },
          t1: { html: "<small>thread 1</small>fetch_add(1)" },
          t2: { html: "<small>thread 2</small>fetch_add(1)" },
        },
      },
      { c: "Choosing an ordering", s: { rule: { o: 1 } } },
    ],
  });

  S("A8.1", {
    title: "Tasks on a few worker threads",
    actors: {
      w1: { k: "box", x: 40, y: 40, w: 340, html: "<small>worker 1</small>task A" },
      w2: { k: "box", x: 420, y: 40, w: 340, html: "<small>worker 2</small>task B" },
      q: { k: "row", x: 40, y: 220, cells: ["C", "D", "E", "F"] },
      ql: { k: "lbl", x: 40, y: 190, html: "ready tasks" },
      blk: {
        k: "text",
        x: 40,
        y: 350,
        w: 720,
        html: "Task A hashes a big file without awaiting: worker 1 is stuck, C to F wait longer",
      },
      fix: {
        k: "text",
        x: 40,
        y: 350,
        w: 720,
        html: C("spawn_blocking") + " moves heavy work to a separate pool; the workers keep polling tasks",
      },
      js: { k: "card", x: 40, y: 520, html: "JoinSet collects results as tasks finish." },
    },
    steps: [
      {
        c: "Tokio runs many cheap tasks on a few worker threads",
        s: { w1: { o: 1 }, w2: { o: 1 }, q: { o: 1 }, ql: { o: 1 } },
      },
      {
        ch: "Blocking",
        c: "A task that blocks holds its worker hostage",
        q: [
          "Why is blocking inside a task bad?",
          ["The worker can't run other tasks meanwhile", "It's unsafe", "It panics"],
          0,
          "Async workers only switch tasks at .await points.",
        ],
        s: { blk: { o: 1 }, w1: { cls: "lo", html: "<small>worker 1</small>task A (blocked)" } },
      },
      {
        ch: "The fix",
        c: "Hand blocking work to spawn_blocking",
        s: {
          blk: { o: 0 },
          fix: { o: 1 },
          w1: { cls: "", html: "<small>worker 1</small>task C" },
          q: { cells: ["D", "E", "F"] },
        },
      },
      { c: "And gather the results", s: { js: { o: 1 } } },
    ],
  });
})();
