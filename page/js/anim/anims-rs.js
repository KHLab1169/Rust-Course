/* Rust course animations. */
function anCode(H, lines, x, y, size) {
  var c = H.el(
    "an-code",
    lines
      .map(function (l) {
        return "<div>" + l + "</div>";
      })
      .join(""),
  );
  if (size) {
    c.style.fontSize = size + "px";
    c.style.lineHeight = Math.round(size * 1.55) + "px";
  }
  H.put(c, x, y, 1);
  return c;
}
function anHi(code, k) {
  [].forEach.call(code.children, function (d, n) {
    d.classList.toggle("an-on", n === k);
  });
}
function anSpan(t, ranges) {
  for (var k = 0; k < ranges.length; k++) if (t >= ranges[k][0] && t < ranges[k][1]) return k;
  return -1;
}

ANIM.def(
  "3.2",
  ANIM_DIVMOD({
    op: "/",
    lang: "Rust",
    code: [
      'let hours   = total <span class="k">/</span> 3600;  <span class="c">// full hours</span>',
      'let left    = total <span class="lo">%</span> 3600;  <span class="c">// left: 61</span>',
      'let minutes = left <span class="k">/</span> 60;     <span class="c">// full minutes</span>',
      'let seconds = left <span class="lo">%</span> 60;     <span class="c">// seconds left</span>',
    ],
  }),
);

/* 4.1 ownership: a move, a clone, and a copy */
ANIM.def("4.1", {
  title: "Ownership: move, clone and copy",
  dur: 38,
  checks: [
    {
      t: 11.9,
      q: 's1 was moved into s2. What happens at <code>println!("{s1}")</code>?',
      opts: ["A compile error", "It prints hi", "It prints an empty line"],
      a: 0,
      why: "After a move, s1 is no longer valid, and the compiler checks every use.",
    },
    {
      t: 31.1,
      q: "<code>let b = a;</code> with an integer. Can you still use a?",
      opts: ["Yes, the integer is copied", "No, a moved into b"],
      a: 0,
      why: "Integers live on the stack and implement Copy, so nothing moves.",
    },
  ],
  chaps: [
    [0, "A String"],
    [6, "The move"],
    [12, "Use after move"],
    [20, "clone()"],
    [29, "Integers copy"],
  ],
  caps: [
    [0, "A String has two parts: a small part on the stack, and its text on the heap"],
    [2, '<code>let s1 = String::from("hi");</code> s1 owns the text'],
    [
      6,
      "<code>let s2 = s1;</code> moves ownership. Only the stack part is copied; the text stays where it is.",
    ],
    [9.5, "Now <code>s1</code> is no longer valid, so the text never has two owners"],
    [12, "Using <code>s1</code> after the move is a compile error, caught before the program runs"],
    [20, "<code>s2.clone()</code> copies the heap text too"],
    [23.5, "Two owners, two separate strings: each one is freed on its own"],
    [29, "Integers live entirely on the stack, so <code>let b = a;</code> simply copies them"],
    [
      33,
      "<code>a</code> and <code>b</code> both stay usable. Moves only show up with types that own heap data, like String.",
    ],
  ],
  build: function (stage, H) {
    var put = H.put,
      prog = H.prog,
      vis = H.vis;
    var cA = anCode(
      H,
      [
        '<span class="k">let</span> s1 = String::from("hi");',
        '<span class="k">let</span> s2 = s1;',
        'println!("{s1}");  <span class="c">// uses s1</span>',
      ],
      40,
      24,
      26,
    );
    var cB = anCode(
      H,
      ['<span class="k">let</span> s2 = s1;', '<span class="k">let</span> s3 = s2.clone();'],
      40,
      24,
      26,
    );
    var cC = anCode(
      H,
      [
        '<span class="k">let</span> a = 5;',
        '<span class="k">let</span> b = a;',
        'println!("{a} {b}");  <span class="c">// fine</span>',
      ],
      40,
      24,
      26,
    );
    var lS = H.el("an-lbl", "stack"),
      lH = H.el("an-lbl", "heap");
    function sbox(name) {
      var b = H.el("an-box2", "<small>" + name + "</small>ptr · len 2 · cap 2");
      b.style.width = "350px";
      return b;
    }
    var s1 = sbox("s1"),
      s2 = sbox("s2"),
      s3 = sbox("s3");
    var h1 = H.el("an-box2", "<small>text</small>h i"),
      h2 = H.el("an-box2", "<small>text (a copy)</small>h i");
    [h1, h2].forEach(function (h) {
      h.style.width = "200px";
    });
    var a1 = H.el("an-line", null),
      a2 = H.el("an-line", null),
      a3 = H.el("an-line", null);
    var stamp = H.el("an-stamp", "moved");
    var err = H.el(
      "an-err-box",
      "error[E0382]: borrow of moved value: `s1`<br>value borrowed here after move",
    );
    var ia = H.el("an-box2", "<small>a</small>5"),
      ib = H.el("an-box2", "<small>b</small>5");
    [ia, ib].forEach(function (b) {
      b.style.width = "350px";
    });
    var note = H.el(
      "an-eq",
      '<span style="font-size:26px;color:var(--muted)">nothing here:<br>an integer<br>has no heap part</span>',
    );
    return function (t) {
      var oA = vis(t, 0, 20.4),
        oB = vis(t, 20, 29.4),
        oC = vis(t, 29, 99),
        oAB = vis(t, 0, 29.4);
      put(cA, 40, 24, oA);
      put(cB, 40, 24, oB);
      put(cC, 40, 24, oC);
      anHi(
        cA,
        anSpan(t, [
          [2, 6],
          [6, 12],
          [12, 20],
        ]),
      );
      anHi(
        cB,
        anSpan(t, [
          [99, 99],
          [20.6, 29],
        ]),
      );
      anHi(
        cC,
        anSpan(t, [
          [29.6, 31],
          [31, 33],
          [33, 38],
        ]),
      );
      put(lS, 40, 240, 1);
      put(lH, 550, 240, 1);
      put(s1, 40, 280, prog(t, 2.4, 2.9) * oAB);
      s1.classList.toggle("dim", t > 9.5);
      put(h1, 550, 320, prog(t, 3.2, 3.7) * oAB);
      H.line(a1, 390, 330, 546, 360, prog(t, 4, 4.5) * (1 - prog(t, 8.3, 8.8)));
      put(s2, 40, 400, prog(t, 7, 7.5) * oAB);
      H.line(a2, 390, 450, 546, 380, prog(t, 8.6, 9.3) * oAB);
      put(stamp, 250, 272, prog(t, 9.5, 9.9) * oAB, 1 + 0.3 * (1 - prog(t, 9.5, 9.9)));
      stamp.style.transform += " rotate(-8deg)";
      put(err, 40, 600, vis(t, 12.6, 20.2));
      put(s3, 40, 520, prog(t, 21.5, 22) * oB);
      put(h2, 550, 540, prog(t, 22.5, 23) * oB);
      H.line(a3, 390, 570, 546, 590, prog(t, 23.5, 24) * oB);
      put(ia, 40, 280, prog(t, 29.8, 30.3));
      put(ib, 40, 400, prog(t, 31.2, 31.7));
      put(note, 550, 290, prog(t, 32, 32.5));
      ib.style.boxShadow = ia.style.boxShadow = t > 33 ? "0 0 0 8px var(--blue-soft)" : "none";
    };
  },
});

/* 4.3 borrowing: many readers or one writer */
ANIM.def("4.3", {
  title: "Borrowing: many readers or one writer",
  dur: 34,
  checks: [
    {
      t: 6.3,
      q: "r1 already reads s. Can a second <code>&s</code> read it too?",
      opts: ["Yes, any number of readers", "No, only one reference at a time"],
      a: 0,
      why: "Shared references only read, so they never get in each other's way.",
    },
    {
      t: 24.4,
      q: "w, a <code>&mut</code> borrow, is still in use. Can <code>r = &s</code> read s now?",
      opts: ["No, the compiler refuses", "Yes, reading is always fine"],
      a: 0,
      why: "While a writer is active, nobody else may look: many readers or one writer.",
    },
  ],
  chaps: [
    [0, "Readers (&)"],
    [12, "A writer (&mut)"],
    [24, "Both at once?"],
    [30, "The rule"],
  ],
  caps: [
    [0, '<code>s</code> owns the string "hello"'],
    [3, "<code>let r1 = &s;</code> borrows it to read. The owner keeps it."],
    [6, "A second reader is fine too: shared references (<code>&</code>) only read"],
    [9, "Any number of readers can look at the same value at once"],
    [12, "Now a writer: <code>let w = &mut s;</code> borrows s so it can change it"],
    [17, '<code>w.push_str(" world")</code> changes s through the reference'],
    [24, "While the writer is still in use, nobody may read s"],
    [26, "The compiler refuses the program, so this mistake can never run"],
    [30, "The rule: many readers <b>or</b> one writer, never both at the same time"],
  ],
  build: function (stage, H) {
    var put = H.put,
      prog = H.prog,
      vis = H.vis;
    var cA = anCode(
      H,
      [
        '<span class="k">let</span> s = String::from("hello");',
        '<span class="k">let</span> r1 = &s;',
        '<span class="k">let</span> r2 = &s;',
        'println!("{r1} {r2}");',
      ],
      40,
      24,
      26,
    );
    var cB = anCode(
      H,
      [
        '<span class="k">let mut</span> s = String::from("hello");',
        '<span class="k">let</span> w = <span class="lo">&mut</span> s;',
        'w.push_str(" world");',
      ],
      40,
      24,
      26,
    );
    var cC = anCode(
      H,
      [
        '<span class="k">let mut</span> s = String::from("hello");',
        '<span class="k">let</span> w = <span class="lo">&mut</span> s;',
        '<span class="k">let</span> r = &s;  <span class="c">// a reader…</span>',
        'w.push_str("!");  <span class="c">// …while w is in use</span>',
      ],
      40,
      24,
      26,
    );
    var sv = H.el("an-box2", '<small>s (the owner)</small><span class="an-sv">"hello"</span>');
    sv.style.width = "340px";
    var svText = sv.querySelector(".an-sv");
    function ref(name, sub, cls) {
      var b = H.el("an-box2 " + (cls || ""), "<small>" + sub + "</small>" + name);
      b.style.width = "220px";
      return b;
    }
    var r1 = ref("r1: &s", "reads"),
      r2 = ref("r2: &s", "reads"),
      w = ref("w: &mut s", "writes", "lo"),
      rr = ref("r: &s", "wants to read");
    var l1 = H.el("an-line", null),
      l2 = H.el("an-line", null),
      lw = H.el("an-line lo", null),
      lr = H.el("an-line bad", null);
    var no = H.el("an-big-t", '<span class="an-no">✗</span>');
    var err = H.el(
      "an-err-box",
      "error[E0502]: cannot borrow `s` as immutable because it is also borrowed as mutable",
    );
    var card = H.el(
      "an-card",
      'Many readers <span style="color:var(--blue)">or</span> one writer, never both at once',
    );
    return function (t) {
      var oA = vis(t, 0, 12.4),
        oB = vis(t, 12, 24.4),
        oC = vis(t, 24, 99);
      put(cA, 40, 24, oA);
      put(cB, 40, 24, oB);
      put(cC, 40, 24, oC);
      anHi(
        cA,
        anSpan(t, [
          [0.5, 3],
          [3, 6],
          [6, 9],
          [9, 12],
        ]),
      );
      anHi(
        cB,
        anSpan(t, [
          [12.4, 14],
          [14, 17],
          [17, 24],
        ]),
      );
      anHi(
        cC,
        anSpan(t, [
          [99, 99],
          [99, 99],
          [24.5, 30],
        ]),
      );
      put(sv, 230, 290, prog(t, 0.4, 0.9));
      svText.textContent = t >= 18.5 ? (t >= 24 ? '"hello world"' : '"hello world"') : '"hello"';
      sv.style.boxShadow = t >= 18.5 && t < 20.5 ? "0 0 0 9px var(--an-lo-soft)" : "none";
      put(r1, 40, 470, prog(t, 3.4, 3.9) * oA);
      H.line(l1, 150, 466, 330, 386, prog(t, 4, 4.5) * oA);
      put(r2, 300, 470, prog(t, 6.4, 6.9) * oA);
      H.line(l2, 410, 466, 400, 386, prog(t, 7, 7.5) * oA);
      var ow = prog(t, 14.4, 14.9) * Math.max(oB, oC);
      put(w, 540, 470, ow);
      H.line(lw, 650, 466, 500, 386, prog(t, 15, 15.5) * Math.max(oB, oC));
      put(rr, 40, 470, prog(t, 24.6, 25.1) * oC);
      H.line(lr, 150, 466, 330, 386, prog(t, 25.1, 25.6) * oC);
      put(no, 224, 400, prog(t, 26, 26.3) * oC);
      put(err, 40, 600, vis(t, 26, 30.2));
      put(card, 40, 600, prog(t, 30, 30.5));
    };
  },
});

/* 6.2 match: the first arm that fits wins */
ANIM.def("6.2", {
  title: "match tries each arm in order",
  dur: 30,
  checks: [
    {
      t: 5.4,
      q: "n is 7. Which arm matches?",
      opts: ['<code>1..=9 => "small"</code>', '<code>_ => "big"</code>', '<code>0 => "zero"</code>'],
      a: 0,
      why: "Arms are tried top to bottom, and 7 is the first fit for 1..=9.",
    },
    {
      t: 16,
      q: "42 missed the first two arms. What happens?",
      opts: ['<code>_</code> catches it: "big"', "The program crashes", "size stays empty"],
      a: 0,
      why: "_ matches anything, which is why the compiler insists on a catch-all.",
    },
  ],
  chaps: [
    [0, "n = 7"],
    [12, "n = 42"],
    [21, "Without _"],
  ],
  caps: [
    [0, "<code>match</code> compares n with each pattern, top to bottom"],
    [2, "n is 7. Is it 0? No."],
    [5.5, "Is it in <code>1..=9</code>? Yes: the first pattern that fits wins"],
    [8, 'So size is "small", and the arms below it are never checked'],
    [12, "n is 42. Not 0, not in <code>1..=9</code>…"],
    [17, "<code>_</code> matches anything, so it catches every number the arms above missed"],
    [21, "Take away <code>_</code> and Rust refuses to compile"],
    [22.5, "Every possible value of n must be covered: that is what exhaustive means"],
    [27, "Specific patterns first, a catch-all last"],
  ],
  build: function (stage, H) {
    var put = H.put,
      prog = H.prog,
      vis = H.vis,
      lerp = H.lerp;
    var head = H.el(
      "an-eq",
      '<code><span style="color:var(--blue);font-weight:600">let</span> size = <span style="color:var(--blue);font-weight:600">match</span> n {</code>',
    );
    var tail = H.el("an-eq", "<code>};</code>");
    var AY = [116, 206, 296],
      ARMS = ['0 => "zero",', '1..=9 => "small",', '_ => "big",'];
    var arms = ARMS.map(function (a) {
      return H.el("an-arm", a);
    });
    var marks = ARMS.map(function () {
      return H.el("an-big-t", "");
    });
    var tok = H.el("an-token", "7");
    var res = H.el("an-big-t", "");
    var err = H.el(
      "an-err-box",
      "error[E0004]: non-exhaustive patterns: `i32::MIN..=-1_i32` and `10_i32..=i32::MAX` not covered",
    );
    var runs = [
      {
        s: 2,
        n: 7,
        v: [
          [3, 0, 0],
          [5.5, 1, 1],
        ],
        res: 8,
        out: "small",
      },
      {
        s: 12,
        n: 42,
        v: [
          [13, 0, 0],
          [14.6, 1, 0],
          [16.2, 2, 1],
        ],
        res: 18,
        out: "big",
      },
    ];
    return function (t) {
      put(head, 40, 40, 1);
      put(tail, 40, 380, 1);
      var run = t >= 12 ? runs[1] : runs[0],
        r = run;
      tok.textContent = String(r.n);
      var y = 40,
        x = 60;
      r.v.forEach(function (v) {
        y = lerp(y, AY[v[1]], prog(t, v[0], v[0] + 0.8));
      });
      put(tok, x, y, t < 21 ? vis(t, r.s, r === runs[0] ? 12 : 21) : 0);
      arms.forEach(function (a, k) {
        var st = "";
        r.v.forEach(function (v) {
          if (v[1] === k && t >= v[0] + 1.2 && t < 21) st = v[2] ? "hit" : "miss";
        });
        a.className = "an-a an-arm " + st;
        var o = prog(t, 0.2, 0.7);
        if (k === 2) o *= 1 - 0.75 * prog(t, 21.2, 21.8);
        put(a, 230, AY[k], o);
        marks[k].innerHTML =
          st === "hit" ? '<span class="an-ok">✓</span>' : st === "miss" ? '<span class="an-no">✗</span>' : "";
        put(marks[k], 714, AY[k] + 4, st ? 1 : 0);
      });
      arms[2].style.textDecoration = t >= 21.2 ? "line-through" : "none";
      res.innerHTML = '<code>size = <span style="color:var(--an-good)">"' + r.out + '"</span></code>';
      put(res, 40, 470, t < 21 ? vis(t, r.res, r === runs[0] ? 12 : 21) : 0);
      put(err, 40, 470, prog(t, 22.5, 23));
    };
  },
  tryit: {
    label: "Type a value for <code>n</code> and see which arm matches",
    value: "7",
    run: function (v) {
      v = v.trim();
      if (!/^-?\d{1,9}$/.test(v)) return '<p class="an-err">Type a whole number, like 7 or 42.</p>';
      var n = Number(v),
        k = n === 0 ? 0 : n >= 1 && n <= 9 ? 1 : 2,
        A = ['0 => "zero"', '1..=9 => "small"', '_ => "big"'],
        out = ["zero", "small", "big"];
      return (
        '<ol class="an-rows">' +
        A.map(function (a, i) {
          return (
            "<li" +
            (i === k ? ' class="on"' : "") +
            "><span>" +
            ANIM.H.esc(a) +
            "</span><span>" +
            (i < k
              ? '<span class="an-no">✗</span> no match'
              : i === k
                ? '<span class="an-ok">✓</span> first match'
                : "not checked") +
            "</span></li>"
          );
        }).join("") +
        '</ol><p class="an-res">size = "' +
        out[k] +
        '"</p>'
      );
    },
  },
});

/* 9.2 the ? operator: the happy path, and the early exit */
ANIM.def("9.2", {
  title: "? keeps going on Ok and leaves early on Err",
  dur: 31,
  chaps: [
    [0, '"41"'],
    [10, '"abc"'],
    [19, '"200"'],
  ],
  checks: [
    {
      t: 12.9,
      q: '<code>to_number("abc")</code> gives an Err. What does <code>?</code> do?',
      opts: ["Returns that Err from read_age right away", "Skips the line and carries on", "Panics"],
      a: 0,
      why: "? unwraps an Ok, and on an Err it returns the error to the caller immediately.",
    },
    {
      t: 22.4,
      q: "200 is a number, but check_range says it is too old. What does read_age return?",
      opts: ['Err("too old")', "Ok(200)"],
      a: 0,
      why: "The second ? sees an Err and returns it.",
    },
  ],
  caps: [
    [0, "Each <code>?</code> either unwraps an Ok value or returns the Err straight away"],
    [1, '"41": to_number gives Ok(41), and ? unwraps it to 41'],
    [4.5, "check_range(41) is Ok too"],
    [7.5, "So read_age returns Ok(41)"],
    [10, '"abc": to_number gives an Err…'],
    [13.5, "…and ? returns it at once. The lines below never run."],
    [19, '"200": it is a number, so the first ? passes'],
    [22.5, "check_range says too old: the second ? returns that Err"],
    [28, "? keeps the happy path flat: no match needed at every step"],
  ],
  build: function (stage, H) {
    var put = H.put,
      prog = H.prog,
      lerp = H.lerp;
    var code = anCode(
      H,
      [
        '<span class="k">fn</span> read_age(s: &str) -> Result&lt;u8, String&gt; {',
        '    <span class="k">let</span> n = to_number(s)<span class="lo">?</span>;',
        '    <span class="k">let</span> n = check_range(n)<span class="lo">?</span>;',
        "    Ok(n)",
        "}",
      ],
      40,
      20,
      24,
    );
    var lOk = H.el("an-lbl", "Ok path"),
      lErr = H.el("an-lbl", '<span style="color:var(--an-bad)">Err: leave early</span>');
    var trackOk = H.el("an-line", null),
      trackErr = H.el("an-line bad", null);
    var S = ["to_number(s)?", "check_range(n)?", "Ok(n)"].map(function (x) {
      var b = H.el("an-box2", x);
      b.style.width = "236px";
      b.style.fontSize = "22px";
      b.style.textAlign = "center";
      return b;
    });
    var exit = H.el("an-box2", "return Err(…)");
    exit.style.borderColor = "var(--an-bad)";
    exit.style.width = "236px";
    exit.style.fontSize = "22px";
    exit.style.textAlign = "center";
    var tok = H.el("an-token", "");
    tok.style.width = "130px";
    var res = H.el("an-big-t", "");
    var SX = [24, 282, 540],
      SY = 330,
      EY = 520;
    var runs = [
      { s: 1, e: 10, v: '"41"', fail: -1, out: "Ok(41)" },
      { s: 10, e: 19, v: '"abc"', fail: 0, out: "Err(\"'abc' is not a number\")" },
      { s: 19, e: 28, v: '"200"', fail: 1, out: 'Err("too old")' },
    ];
    return function (t) {
      put(code, 40, 20, 1);
      var r = t < 10 ? runs[0] : t < 19 ? runs[1] : runs[2],
        rel = t - r.s;
      anHi(code, rel < 3.5 ? 1 : r.fail === 0 ? 1 : rel < 6.5 ? 2 : 3);
      put(lOk, 40, 290, 1);
      put(lErr, 40, 490, 1);
      H.line(trackOk, 250, 370, 300, 370, 1);
      H.line(trackErr, 150, 410, 150 + 1, EY + 40, 0);
      S.forEach(function (b, k) {
        put(b, SX[k], SY, 1);
        var skipped = r.fail >= 0 && k > r.fail && rel > 3.5 + 3 * r.fail;
        b.style.opacity = skipped ? 0.35 : 1;
        b.style.borderColor =
          r.fail === k && rel > 2.6 + 3 * k
            ? "var(--an-bad)"
            : k <= Math.floor((rel - 1.5) / 3) && r.fail !== k
              ? "var(--an-good)"
              : "";
      });
      put(exit, 540, EY, r.fail >= 0 ? prog(rel, 2.8 + 3 * r.fail, 3.2 + 3 * r.fail) : 0.35);
      var x = SX[0] + 40,
        y = SY - 80,
        k;
      for (k = 0; k < 3; k++) {
        if (r.fail >= 0 && k > r.fail) break;
        x = lerp(x, SX[k] + 40, prog(rel, 3 * k, 3 * k + 1));
      }
      if (r.fail >= 0) {
        var d = prog(rel, 3 + 3 * r.fail, 4.4 + 3 * r.fail);
        x = lerp(x, 600, d);
        y = lerp(y, EY - 90, d);
      }
      tok.textContent = r.v;
      tok.style.background = r.fail >= 0 && rel > 2.6 + 3 * r.fail ? "var(--an-bad)" : "var(--blue)";
      put(tok, x, y, H.vis(t, r.s, r.e));
      res.innerHTML =
        '<code style="font-size:34px;color:' +
        (r.fail >= 0 ? "var(--an-bad)" : "var(--an-good)") +
        '">read_age(' +
        r.v +
        ") = " +
        r.out +
        "</code>";
      put(
        res,
        40,
        640,
        prog(rel, r.fail >= 0 ? 4.6 + 3 * r.fail : 6.6, r.fail >= 0 ? 5 + 3 * r.fail : 7) *
          (t < 28 ? H.vis(t, r.s, r.e) : 1),
      );
    };
  },
});

/* 10.3 lifetimes: a returned reference can only live as long as the shorter input */
ANIM.def("10.3", {
  title: "Lifetimes: the result lives only as long as both inputs",
  dur: 28,
  chaps: [
    [0, "Used inside"],
    [14, "Used after"],
  ],
  checks: [
    {
      t: 6.9,
      q: "longest returns <code>&'a str</code> with both inputs <code>&'a</code>. How long can the result be used?",
      opts: ["Only while both s1 and s2 are alive", "As long as s1 is alive", "Forever"],
      a: 0,
      why: "'a becomes the shorter of the two lifetimes, because the result might point at either input.",
    },
    {
      t: 18.9,
      q: "Now r is used after s2's block has ended. Will it compile?",
      opts: ["No: r might point at s2, which is gone", "Yes: s1 is still alive"],
      a: 0,
      why: "The compiler doesn't know which string longest returns, so it uses the shorter lifetime.",
    },
  ],
  caps: [
    [0, "Each bar shows how long a value lives"],
    [1, "s1 lives for the whole of main"],
    [3, "s2 is made inside an inner block, so it is dropped at that block's closing brace"],
    [5, "<code>&lt;'a&gt;</code> ties the result to the shorter of the two lifetimes"],
    [7, "Here r is used inside the block, while both strings are alive: fine"],
    [14, "Move the println! after the block…"],
    [19, "…and r would outlive s2. The compiler refuses: s2 does not live long enough"],
    [
      24,
      "Lifetimes don't change how long values live; they let the compiler check that references never outlive them",
    ],
  ],
  build: function (stage, H) {
    var put = H.put,
      prog = H.prog,
      vis = H.vis,
      lerp = H.lerp;
    var sig = H.el(
      "an-eq",
      "<code style=\"font-size:20px\"><span style=\"color:var(--blue);font-weight:600\">fn</span> longest&lt;'a&gt;(x: &'a str, y: &'a str) -&gt; &'a str</code>",
    );
    sig.style.fontSize = "20px";
    var cA = anCode(
      H,
      [
        '<span class="k">let</span> s1 = String::from("long string");',
        "{",
        '    <span class="k">let</span> s2 = String::from("xyz");',
        '    <span class="k">let</span> r = longest(&s1, &s2);',
        '    println!("{r}");  <span class="c">// inside the block</span>',
        "}",
      ],
      40,
      64,
      22,
    );
    var cB = anCode(
      H,
      [
        '<span class="k">let</span> s1 = String::from("long string");',
        '<span class="k">let</span> r;',
        "{",
        '    <span class="k">let</span> s2 = String::from("xyz");',
        "    r = longest(&s1, &s2);",
        "}",
        'println!("{r}");  <span class="c">// after the block</span>',
      ],
      40,
      64,
      22,
    );
    function bar(label, cls) {
      var b = H.el("an-bar " + (cls || ""), "<span>" + label + "</span>");
      return b;
    }
    var b1 = bar("s1"),
      b2 = bar("s2"),
      br = bar("r", "lo"),
      over = H.el("an-bar bad", "");
    var err = H.el("an-err-box", "error[E0597]: `s2` does not live long enough");
    var X0 = 120,
      X1 = 740,
      S2a = 260,
      S2b = 540;
    function setBar(b, x1, x2, y, o) {
      b.style.width = Math.max(0, x2 - x1) + "px";
      put(b, x1, y, o);
    }
    return function (t) {
      put(sig, 40, 20, 1);
      var oA = vis(t, 0, 14.4),
        oB = vis(t, 14, 99);
      put(cA, 40, 64, oA);
      put(cB, 40, 64, oB);
      anHi(
        cA,
        anSpan(t, [
          [1, 3],
          [99, 99],
          [3, 5],
          [5, 7],
          [7, 14],
        ]),
      );
      anHi(
        cB,
        anSpan(t, [
          [99, 99],
          [99, 99],
          [99, 99],
          [99, 99],
          [15, 17],
          [99, 99],
          [17, 24],
        ]),
      );
      setBar(b1, X0, lerp(X0, X1, prog(t, 1, 2.2)), 400, prog(t, 1, 1.3));
      setBar(b2, S2a, lerp(S2a, S2b, prog(t, 3, 4.2)), 460, prog(t, 3, 3.3));
      var rEnd = t < 14 ? lerp(330, 470, prog(t, 7, 8.5)) : lerp(330, 700, prog(t, 16, 19));
      setBar(br, 330, rEnd, 520, t < 14 ? prog(t, 7, 7.3) : prog(t, 15.6, 16));
      var ov = t >= 14 && rEnd > S2b;
      setBar(over, S2b, rEnd, 520, ov ? 1 : 0);
      br.style.borderColor = t >= 8.5 && t < 14 ? "var(--an-good)" : "";
      put(err, 40, 600, prog(t, 19, 19.5));
    };
  },
});

/* 13.2 an iterator chain hands items through one at a time */
ANIM.def("13.2", {
  title: "An iterator chain, one item at a time",
  dur: 28,
  chaps: [
    [0, "1 and 2"],
    [10, "3 and 4"],
    [17, "5 and 6"],
  ],
  checks: [
    {
      t: 6.4,
      q: "2 reaches the filter. What happens to it?",
      opts: ["It passes, then map makes it 4", "It is dropped", "It is squared first, then filtered"],
      a: 0,
      why: "2 is even, so it passes the filter, and map runs only on what passes.",
    },
    {
      t: 22.4,
      q: "What does total end up as: 2² + 4² + 6²?",
      opts: ["56", "12", "91"],
      a: 0,
      why: "4 + 16 + 36 = 56.",
    },
  ],
  caps: [
    [0, "An iterator chain hands items through one at a time"],
    [3, "1 is odd, so filter drops it"],
    [6.5, "2 passes the filter, map squares it, and sum adds 4"],
    [10, "3 is dropped"],
    [13.5, "4 becomes 16: the total is 20"],
    [17, "5 is dropped"],
    [20.5, "6 becomes 36: the total is 56"],
    [24.5, "Nothing runs until sum asks for items: iterators are lazy"],
  ],
  build: function (stage, H) {
    var put = H.put,
      prog = H.prog,
      lerp = H.lerp;
    var code = anCode(
      H,
      [
        '<span class="k">let</span> v = vec![1, 2, 3, 4, 5, 6];',
        '<span class="k">let</span> total: i32 = v',
        "    .iter()",
        "    .filter(|n| *n % 2 == 0)",
        "    .map(|n| n * n)",
        "    .sum();",
      ],
      40,
      20,
      24,
    );
    var st = ["filter: even?", "map: n × n", "sum"].map(function (x) {
      var b = H.el("an-box2", x);
      b.style.width = "206px";
      b.style.fontSize = "22px";
      b.style.textAlign = "center";
      return b;
    });
    var SX = [150, 370, 590],
      SY = 470;
    var chips = [1, 2, 3, 4, 5, 6].map(function (n) {
      var c = H.el("an-token", String(n));
      c.style.width = "58px";
      c.style.height = "58px";
      c.style.fontSize = "26px";
      return c;
    });
    var tot = H.el("an-big-t", "");
    return function (t) {
      put(code, 40, 20, 1);
      var cur = Math.floor((t - 3) / 3.5);
      anHi(code, t < 3 ? -1 : t > 24.5 ? 5 : [3, 4, 5][Math.min(2, Math.floor(((t - 3) % 3.5) / 1.1))]);
      st.forEach(function (b, k) {
        put(b, SX[k], SY, 1);
      });
      var sum = 0;
      chips.forEach(function (c, i) {
        var n = i + 1,
          s = 3 + 3.5 * i,
          even = n % 2 === 0;
        var qx = 40 + 66 * i,
          qy = 330;
        var x = qx,
          y = qy,
          o = 1,
          a = prog(t, s, s + 0.8);
        var a1 = prog(t, s, s + 0.4),
          a2 = prog(t, s + 0.4, s + 0.8);
        y = lerp(qy, SY - 74, a1);
        x = lerp(qx, SX[0] + 64, a2);
        if (!even) {
          var dr = prog(t, s + 1, s + 2);
          y += 160 * dr;
          o = 1 - dr;
        } else {
          var b = prog(t, s + 1.1, s + 1.9),
            d = prog(t, s + 2.2, s + 3);
          x = lerp(x, SX[1] + 64, b);
          x = lerp(x, SX[2] + 64, d);
          if (t >= s + 1.9) c.textContent = String(n * n);
          o = 1 - prog(t, s + 3, s + 3.3);
          if (t >= s + 3) sum += n * n;
        }
        if (t < s + 1.9) c.textContent = String(n);
        c.style.background = !even && t >= s + 0.9 ? "var(--an-bad)" : "var(--blue)";
        put(c, x, y, o * prog(t, 0.3, 0.8));
      });
      tot.innerHTML = '<code>total = <span style="color:var(--an-good)">' + sum + "</span></code>";
      put(tot, 520, 600, prog(t, 1, 1.5));
    };
  },
});

/* 15.4 Rc gives shared ownership; RefCell checks borrows while the program runs */
ANIM.def("15.4", {
  title: "Rc shares ownership; RefCell checks borrows at run time",
  dur: 28,
  chaps: [
    [0, "Rc::clone"],
    [8, "borrow_mut"],
    [17, "Two writers"],
  ],
  checks: [
    {
      t: 7.9,
      q: "After <code>Rc::clone(&shared)</code>, how many Vecs are there?",
      opts: ["One, with two owners", "Two copies"],
      a: 0,
      why: "Rc::clone copies the pointer and adds 1 to the count; the data is shared.",
    },
    {
      t: 22.9,
      q: "w1 still holds a <code>borrow_mut()</code>. What does the second <code>borrow_mut()</code> do?",
      opts: ["Panics while the program runs", "Waits for w1", "Fails to compile"],
      a: 0,
      why: "RefCell enforces one writer at a time at run time, by panicking.",
    },
  ],
  caps: [
    [0, "<code>Rc::new</code> puts the value on the heap with an owner count of 1"],
    [4, "<code>Rc::clone(&shared)</code> adds an owner: same Vec, count 2"],
    [8, "<code>a.borrow_mut()</code> takes the one write access that RefCell allows…"],
    [10, "…pushes 2, and gives the access back at the end of the line"],
    [13, "<code>shared.borrow()</code> sees [1, 2]: there was only ever one Vec"],
    [17, "Two borrow_mut() at the same time break the rule"],
    [22.5, "RefCell notices while the program runs and panics: already borrowed"],
    [
      25,
      "Rc: many owners. RefCell: change through a shared handle, with the borrow rules checked at run time",
    ],
  ],
  build: function (stage, H) {
    var put = H.put,
      prog = H.prog,
      vis = H.vis;
    var cA = anCode(
      H,
      [
        '<span class="k">let</span> shared = Rc::new(RefCell::new(vec![1]));',
        '<span class="k">let</span> a = Rc::clone(&shared);',
        "a.borrow_mut().push(2);",
        'println!("{:?}", shared.borrow());',
      ],
      40,
      20,
      22,
    );
    var cB = anCode(
      H,
      [
        '<span class="k">let</span> w1 = shared.borrow_mut();',
        '<span class="k">let</span> w2 = shared.borrow_mut();  <span class="c">// w1 still alive</span>',
      ],
      40,
      20,
      22,
    );
    var heap = H.el("an-box2", "");
    heap.style.width = "300px";
    var ts = H.el("an-name b", "shared"),
      ta = H.el("an-name b", "a");
    var l1 = H.el("an-line", null),
      l2 = H.el("an-line", null);
    var lock = H.el("an-stamp", "writing");
    lock.style.color = "var(--an-lo)";
    lock.style.borderColor = "var(--an-lo)";
    var out = H.el("an-out", "<span>Output</span>[1, 2]");
    var panic = H.el("an-err-box", "thread 'main' panicked: already borrowed: BorrowMutError");
    return function (t) {
      var oA = vis(t, 0, 17.4),
        oB = vis(t, 17, 99);
      put(cA, 40, 20, oA);
      put(cB, 40, 20, oB);
      anHi(
        cA,
        anSpan(t, [
          [0, 4],
          [4, 8],
          [8, 13],
          [13, 17],
        ]),
      );
      anHi(
        cB,
        anSpan(t, [
          [17.5, 20.5],
          [20.5, 28],
        ]),
      );
      var count = t >= 4.6 && t < 17 ? 2 : 1,
        list = t >= 10 ? "[1, 2]" : "[1]";
      heap.innerHTML =
        '<small>heap · Rc count: <b style="color:var(--blue)">' + count + "</b></small>RefCell(" + list + ")";
      put(heap, 420, 340, prog(t, 0.5, 1));
      heap.style.boxShadow = t >= 10 && t < 11.5 ? "0 0 0 9px var(--an-lo-soft)" : "none";
      put(ts, 60, 330, prog(t, 1, 1.4));
      H.line(l1, 200, 350, 414, 370, prog(t, 1.3, 1.8));
      put(ta, 60, 460, prog(t, 4.6, 5) * (t < 17 ? 1 : 0));
      H.line(l2, 140, 478, 414, 400, prog(t, 4.9, 5.4) * (t < 17 ? 1 : 0));
      var w = (t >= 8.4 && t < 11.6) || t >= 18.2;
      put(lock, 600, 300, w ? 1 : 0);
      lock.style.transform += " rotate(-6deg)";
      put(out, 40, 560, prog(t, 13.6, 14) * oA);
      put(panic, 40, 580, prog(t, 22.6, 23.1));
    };
  },
});

/* 16.2 a channel carries values from one thread to another */
ANIM.def("16.2", {
  title: "A channel carries values between threads",
  dur: 26,
  chaps: [
    [0, "Sending"],
    [15, "Closing"],
  ],
  checks: [
    {
      t: 6.9,
      q: "The worker sends 2. What does main's <code>for got in rx</code> loop do?",
      opts: ["Receives 2 and prints got 2", "Waits until all three are sent", "Nothing yet"],
      a: 0,
      why: "rx hands over each value as soon as it arrives.",
    },
    {
      t: 16.9,
      q: "The worker has finished, so its tx is dropped. What happens to <code>for got in rx</code>?",
      opts: ["The loop ends", "It waits forever", "It panics"],
      a: 0,
      why: "When every sender is gone, the channel closes and the loop stops.",
    },
  ],
  caps: [
    [0, "<code>mpsc::channel()</code> gives a sending end (tx) and a receiving end (rx)"],
    [1.5, "The spawned thread takes tx with move and sends 1, 2 and 3"],
    [5.5, "Each value travels through the channel; main prints it as it arrives"],
    [15, "The worker's closure ends, so tx is dropped"],
    [17, "With no senders left, the channel closes and <code>for got in rx</code> stops"],
    [20, "Channels move values between threads without sharing them: ownership travels with the message"],
  ],
  build: function (stage, H) {
    var put = H.put,
      prog = H.prog,
      lerp = H.lerp;
    var code = anCode(
      H,
      [
        '<span class="k">let</span> (tx, rx) = mpsc::channel();',
        'thread::spawn(<span class="k">move</span> || {',
        '    <span class="k">for</span> i <span class="k">in</span> 1..=3 { tx.send(i).unwrap(); }',
        "});",
        '<span class="k">for</span> got <span class="k">in</span> rx { println!("got {got}"); }',
      ],
      40,
      20,
      22,
    );
    var wk = H.el(
      "an-room",
      '<small>spawned thread</small><div class="an-vars"><div>owns <code>tx</code></div></div>',
    );
    wk.style.width = "230px";
    var mn = H.el(
      "an-room",
      '<small>main thread</small><div class="an-vars"><div>reads <code>rx</code></div></div>',
    );
    mn.style.width = "230px";
    var pipe = H.el("an-pipe", ""),
      closed = H.el("an-stamp", "closed");
    var msgs = [1, 2, 3].map(function (n) {
      var c = H.el("an-token", String(n));
      c.style.width = "70px";
      return c;
    });
    var log = H.el("an-out", "");
    var S = [3, 7, 11];
    return function (t) {
      put(code, 40, 20, 1);
      anHi(code, t < 1.5 ? 0 : t < 15 ? 2 : t < 17 ? 3 : 4);
      put(wk, 40, 330, prog(t, 0.5, 1) * (1 - 0.6 * prog(t, 15, 15.6)));
      put(mn, 530, 330, prog(t, 0.5, 1));
      pipe.style.width = "250px";
      put(pipe, 275, 370, prog(t, 0.5, 1));
      pipe.style.opacity = t >= 17 ? 0.4 : 1;
      put(closed, 330, 330, prog(t, 17, 17.4));
      closed.style.transform += " rotate(-6deg)";
      var lines = [];
      msgs.forEach(function (c, i) {
        var a = prog(t, S[i], S[i] + 1.6);
        put(c, lerp(190, 560, a), 365, prog(t, S[i] - 0.2, S[i]) * (1 - prog(t, S[i] + 1.6, S[i] + 1.9)));
        if (t >= S[i] + 1.8) lines.push("got " + (i + 1));
      });
      if (t >= 17.4) lines.push('<span style="font-size:22px">loop ended</span>');
      log.innerHTML = "<span>Output</span>" + (lines.join("<br>") || "");
      put(log, 530, 490, prog(t, 4, 4.4));
    };
  },
});
