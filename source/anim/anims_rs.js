/* Rust course animations. */
function anCode(H, lines, x, y, size) {
  var c = H.el("an-code", lines.map(function (l) { return "<div>" + l + "</div>"; }).join(""));
  if (size) { c.style.fontSize = size + "px"; c.style.lineHeight = Math.round(size * 1.55) + "px"; }
  H.put(c, x, y, 1); return c;
}
function anHi(code, k) { [].forEach.call(code.children, function (d, n) { d.classList.toggle("an-on", n === k); }); }
function anSpan(t, ranges) { for (var k = 0; k < ranges.length; k++) if (t >= ranges[k][0] && t < ranges[k][1]) return k; return -1; }

ANIM.def("3.2", ANIM_DIVMOD({op: "/", lang: "Rust", code: [
  'let hours   = total <span class="k">/</span> 3600;  <span class="c">// full hours</span>',
  'let left    = total <span class="lo">%</span> 3600;  <span class="c">// left: 61</span>',
  'let minutes = left <span class="k">/</span> 60;     <span class="c">// full minutes</span>',
  'let seconds = left <span class="lo">%</span> 60;     <span class="c">// seconds left</span>']}));

/* 4.1 ownership: a move, a clone, and a copy */
ANIM.def("4.1", {
  title: "Ownership: move, clone and copy",
  dur: 38,
  checks: [
    {t: 11.9, q: "s1 was moved into s2. What happens at <code>println!(\"{s1}\")</code>?", opts: ["A compile error", "It prints hi", "It prints an empty line"], a: 0, why: "After a move, s1 is no longer valid, and the compiler checks every use."},
    {t: 31.1, q: "<code>let b = a;</code> with an integer. Can you still use a?", opts: ["Yes, the integer is copied", "No, a moved into b"], a: 0, why: "Integers live on the stack and implement Copy, so nothing moves."}],
  chaps: [[0, "A String"], [6, "The move"], [12, "Use after move"], [20, "clone()"], [29, "Integers copy"]],
  caps: [[0, "A String has two parts: a small part on the stack, and its text on the heap"],
    [2, "<code>let s1 = String::from(\"hi\");</code> s1 owns the text"],
    [6, "<code>let s2 = s1;</code> moves ownership. Only the stack part is copied; the text stays where it is."],
    [9.5, "Now <code>s1</code> is no longer valid, so the text never has two owners"],
    [12, "Using <code>s1</code> after the move is a compile error, caught before the program runs"],
    [20, "<code>s2.clone()</code> copies the heap text too"],
    [23.5, "Two owners, two separate strings: each one is freed on its own"],
    [29, "Integers live entirely on the stack, so <code>let b = a;</code> simply copies them"],
    [33, "<code>a</code> and <code>b</code> both stay usable. Moves only show up with types that own heap data, like String."]],
  build: function (stage, H) {
    var put = H.put, prog = H.prog, vis = H.vis;
    var cA = anCode(H, ["<span class=\"k\">let</span> s1 = String::from(\"hi\");", "<span class=\"k\">let</span> s2 = s1;", "println!(\"{s1}\");  <span class=\"c\">// uses s1</span>"], 40, 24, 26);
    var cB = anCode(H, ["<span class=\"k\">let</span> s2 = s1;", "<span class=\"k\">let</span> s3 = s2.clone();"], 40, 24, 26);
    var cC = anCode(H, ["<span class=\"k\">let</span> a = 5;", "<span class=\"k\">let</span> b = a;", "println!(\"{a} {b}\");  <span class=\"c\">// fine</span>"], 40, 24, 26);
    var lS = H.el("an-lbl", "stack"), lH = H.el("an-lbl", "heap");
    function sbox(name) { var b = H.el("an-box2", "<small>" + name + "</small>ptr · len 2 · cap 2"); b.style.width = "350px"; return b; }
    var s1 = sbox("s1"), s2 = sbox("s2"), s3 = sbox("s3");
    var h1 = H.el("an-box2", "<small>text</small>h i"), h2 = H.el("an-box2", "<small>text (a copy)</small>h i");
    [h1, h2].forEach(function (h) { h.style.width = "200px"; });
    var a1 = H.el("an-line", null), a2 = H.el("an-line", null), a3 = H.el("an-line", null);
    var stamp = H.el("an-stamp", "moved");
    var err = H.el("an-err-box", "error[E0382]: borrow of moved value: `s1`<br>value borrowed here after move");
    var ia = H.el("an-box2", "<small>a</small>5"), ib = H.el("an-box2", "<small>b</small>5");
    [ia, ib].forEach(function (b) { b.style.width = "350px"; });
    var note = H.el("an-eq", "<span style=\"font-size:26px;color:var(--muted)\">nothing here:<br>an integer<br>has no heap part</span>");
    return function (t) {
      var oA = vis(t, 0, 20.4), oB = vis(t, 20, 29.4), oC = vis(t, 29, 99), oAB = vis(t, 0, 29.4);
      put(cA, 40, 24, oA); put(cB, 40, 24, oB); put(cC, 40, 24, oC);
      anHi(cA, anSpan(t, [[2, 6], [6, 12], [12, 20]])); anHi(cB, anSpan(t, [[99, 99], [20.6, 29]])); anHi(cC, anSpan(t, [[29.6, 31], [31, 33], [33, 38]]));
      put(lS, 40, 240, 1); put(lH, 550, 240, 1);
      put(s1, 40, 280, prog(t, 2.4, 2.9) * oAB); s1.classList.toggle("dim", t > 9.5);
      put(h1, 550, 320, prog(t, 3.2, 3.7) * oAB);
      H.line(a1, 390, 330, 546, 360, prog(t, 4, 4.5) * (1 - prog(t, 8.3, 8.8)));
      put(s2, 40, 400, prog(t, 7, 7.5) * oAB);
      H.line(a2, 390, 450, 546, 380, prog(t, 8.6, 9.3) * oAB);
      put(stamp, 250, 272, prog(t, 9.5, 9.9) * oAB, 1 + .3 * (1 - prog(t, 9.5, 9.9)));
      stamp.style.transform += " rotate(-8deg)";
      put(err, 40, 600, vis(t, 12.6, 20.2));
      put(s3, 40, 520, prog(t, 21.5, 22) * oB); put(h2, 550, 540, prog(t, 22.5, 23) * oB);
      H.line(a3, 390, 570, 546, 590, prog(t, 23.5, 24) * oB);
      put(ia, 40, 280, prog(t, 29.8, 30.3)); put(ib, 40, 400, prog(t, 31.2, 31.7)); put(note, 550, 290, prog(t, 32, 32.5));
      ib.style.boxShadow = ia.style.boxShadow = t > 33 ? "0 0 0 8px var(--blue-soft)" : "none";
    };
  }
});

/* 4.3 borrowing: many readers or one writer */
ANIM.def("4.3", {
  title: "Borrowing: many readers or one writer",
  dur: 34,
  checks: [
    {t: 6.3, q: "r1 already reads s. Can a second <code>&s</code> read it too?", opts: ["Yes, any number of readers", "No, only one reference at a time"], a: 0, why: "Shared references only read, so they never get in each other's way."},
    {t: 24.4, q: "w, a <code>&mut</code> borrow, is still in use. Can <code>r = &s</code> read s now?", opts: ["No, the compiler refuses", "Yes, reading is always fine"], a: 0, why: "While a writer is active, nobody else may look: many readers or one writer."}],
  chaps: [[0, "Readers (&)"], [12, "A writer (&mut)"], [24, "Both at once?"], [30, "The rule"]],
  caps: [[0, "<code>s</code> owns the string \"hello\""],
    [3, "<code>let r1 = &s;</code> borrows it to read. The owner keeps it."],
    [6, "A second reader is fine too: shared references (<code>&</code>) only read"],
    [9, "Any number of readers can look at the same value at once"],
    [12, "Now a writer: <code>let w = &mut s;</code> borrows s so it can change it"],
    [17, "<code>w.push_str(\" world\")</code> changes s through the reference"],
    [24, "While the writer is still in use, nobody may read s"],
    [26, "The compiler refuses the program, so this mistake can never run"],
    [30, "The rule: many readers <b>or</b> one writer, never both at the same time"]],
  build: function (stage, H) {
    var put = H.put, prog = H.prog, vis = H.vis;
    var cA = anCode(H, ["<span class=\"k\">let</span> s = String::from(\"hello\");", "<span class=\"k\">let</span> r1 = &s;", "<span class=\"k\">let</span> r2 = &s;", "println!(\"{r1} {r2}\");"], 40, 24, 26);
    var cB = anCode(H, ["<span class=\"k\">let mut</span> s = String::from(\"hello\");", "<span class=\"k\">let</span> w = <span class=\"lo\">&mut</span> s;", "w.push_str(\" world\");"], 40, 24, 26);
    var cC = anCode(H, ["<span class=\"k\">let mut</span> s = String::from(\"hello\");", "<span class=\"k\">let</span> w = <span class=\"lo\">&mut</span> s;", "<span class=\"k\">let</span> r = &s;  <span class=\"c\">// a reader…</span>", "w.push_str(\"!\");  <span class=\"c\">// …while w is in use</span>"], 40, 24, 26);
    var sv = H.el("an-box2", "<small>s (the owner)</small><span class=\"an-sv\">\"hello\"</span>"); sv.style.width = "340px";
    var svText = sv.querySelector(".an-sv");
    function ref(name, sub, cls) { var b = H.el("an-box2 " + (cls || ""), "<small>" + sub + "</small>" + name); b.style.width = "220px"; return b; }
    var r1 = ref("r1: &s", "reads"), r2 = ref("r2: &s", "reads"), w = ref("w: &mut s", "writes", "lo"), rr = ref("r: &s", "wants to read");
    var l1 = H.el("an-line", null), l2 = H.el("an-line", null), lw = H.el("an-line lo", null), lr = H.el("an-line bad", null);
    var no = H.el("an-big-t", "<span class=\"an-no\">✗</span>");
    var err = H.el("an-err-box", "error[E0502]: cannot borrow `s` as immutable because it is also borrowed as mutable");
    var card = H.el("an-card", "Many readers <span style=\"color:var(--blue)\">or</span> one writer, never both at once");
    return function (t) {
      var oA = vis(t, 0, 12.4), oB = vis(t, 12, 24.4), oC = vis(t, 24, 99);
      put(cA, 40, 24, oA); put(cB, 40, 24, oB); put(cC, 40, 24, oC);
      anHi(cA, anSpan(t, [[.5, 3], [3, 6], [6, 9], [9, 12]])); anHi(cB, anSpan(t, [[12.4, 14], [14, 17], [17, 24]])); anHi(cC, anSpan(t, [[99, 99], [99, 99], [24.5, 30]]));
      put(sv, 230, 290, prog(t, .4, .9));
      svText.textContent = t >= 18.5 ? (t >= 24 ? "\"hello world\"" : "\"hello world\"") : "\"hello\"";
      sv.style.boxShadow = (t >= 18.5 && t < 20.5) ? "0 0 0 9px var(--an-lo-soft)" : "none";
      put(r1, 40, 470, prog(t, 3.4, 3.9) * oA); H.line(l1, 150, 466, 330, 386, prog(t, 4, 4.5) * oA);
      put(r2, 300, 470, prog(t, 6.4, 6.9) * oA); H.line(l2, 410, 466, 400, 386, prog(t, 7, 7.5) * oA);
      var ow = prog(t, 14.4, 14.9) * Math.max(oB, oC);
      put(w, 540, 470, ow); H.line(lw, 650, 466, 500, 386, prog(t, 15, 15.5) * Math.max(oB, oC));
      put(rr, 40, 470, prog(t, 24.6, 25.1) * oC); H.line(lr, 150, 466, 330, 386, prog(t, 25.1, 25.6) * oC);
      put(no, 224, 400, prog(t, 26, 26.3) * oC);
      put(err, 40, 600, vis(t, 26, 30.2)); put(card, 40, 600, prog(t, 30, 30.5));
    };
  }
});

/* 6.2 match: the first arm that fits wins */
ANIM.def("6.2", {
  title: "match tries each arm in order",
  dur: 30,
  checks: [
    {t: 5.4, q: "n is 7. Which arm matches?", opts: ["<code>1..=9 => \"small\"</code>", "<code>_ => \"big\"</code>", "<code>0 => \"zero\"</code>"], a: 0, why: "Arms are tried top to bottom, and 7 is the first fit for 1..=9."},
    {t: 16, q: "42 missed the first two arms. What happens?", opts: ["<code>_</code> catches it: \"big\"", "The program crashes", "size stays empty"], a: 0, why: "_ matches anything, which is why the compiler insists on a catch-all."}],
  chaps: [[0, "n = 7"], [12, "n = 42"], [21, "Without _"]],
  caps: [[0, "<code>match</code> compares n with each pattern, top to bottom"],
    [2, "n is 7. Is it 0? No."],
    [5.5, "Is it in <code>1..=9</code>? Yes: the first pattern that fits wins"],
    [8, "So size is \"small\", and the arms below it are never checked"],
    [12, "n is 42. Not 0, not in <code>1..=9</code>…"],
    [17, "<code>_</code> matches anything, so it catches every number the arms above missed"],
    [21, "Take away <code>_</code> and Rust refuses to compile"],
    [22.5, "Every possible value of n must be covered: that is what exhaustive means"],
    [27, "Specific patterns first, a catch-all last"]],
  build: function (stage, H) {
    var put = H.put, prog = H.prog, vis = H.vis, lerp = H.lerp;
    var head = H.el("an-eq", "<code><span style=\"color:var(--blue);font-weight:600\">let</span> size = <span style=\"color:var(--blue);font-weight:600\">match</span> n {</code>");
    var tail = H.el("an-eq", "<code>};</code>");
    var AY = [116, 206, 296], ARMS = ["0 => \"zero\",", "1..=9 => \"small\",", "_ => \"big\","];
    var arms = ARMS.map(function (a) { return H.el("an-arm", a); });
    var marks = ARMS.map(function () { return H.el("an-big-t", ""); });
    var tok = H.el("an-token", "7");
    var res = H.el("an-big-t", "");
    var err = H.el("an-err-box", "error[E0004]: non-exhaustive patterns: `i32::MIN..=-1_i32` and `10_i32..=i32::MAX` not covered");
    var runs = [{ s: 2, n: 7, v: [[3, 0, 0], [5.5, 1, 1]], res: 8, out: "small" }, { s: 12, n: 42, v: [[13, 0, 0], [14.6, 1, 0], [16.2, 2, 1]], res: 18, out: "big" }];
    return function (t) {
      put(head, 40, 40, 1); put(tail, 40, 380, 1);
      var run = t >= 12 ? runs[1] : runs[0], r = run;
      tok.textContent = String(r.n);
      var y = 40, x = 60;
      r.v.forEach(function (v) { y = lerp(y, AY[v[1]], prog(t, v[0], v[0] + .8)); });
      put(tok, x, y, (t < 21 ? vis(t, r.s, r === runs[0] ? 12 : 21) : 0));
      arms.forEach(function (a, k) {
        var st = "";
        r.v.forEach(function (v) { if (v[1] === k && t >= v[0] + 1.2 && t < 21) st = v[2] ? "hit" : "miss"; });
        a.className = "an-a an-arm " + st;
        var o = prog(t, .2, .7); if (k === 2) o *= 1 - .75 * prog(t, 21.2, 21.8);
        put(a, 230, AY[k], o);
        marks[k].innerHTML = st === "hit" ? "<span class=\"an-ok\">✓</span>" : st === "miss" ? "<span class=\"an-no\">✗</span>" : "";
        put(marks[k], 714, AY[k] + 4, st ? 1 : 0);
      });
      arms[2].style.textDecoration = t >= 21.2 ? "line-through" : "none";
      res.innerHTML = "<code>size = <span style=\"color:var(--an-good)\">\"" + r.out + "\"</span></code>";
      put(res, 40, 470, t < 21 ? vis(t, r.res, r === runs[0] ? 12 : 21) : 0);
      put(err, 40, 470, prog(t, 22.5, 23));
    };
  },
  tryit: {
    label: "Type a value for <code>n</code> and see which arm matches",
    value: "7",
    run: function (v) {
      v = v.trim(); if (!/^-?\d{1,9}$/.test(v)) return "<p class=\"an-err\">Type a whole number, like 7 or 42.</p>";
      var n = Number(v), k = n === 0 ? 0 : (n >= 1 && n <= 9) ? 1 : 2, A = ["0 => \"zero\"", "1..=9 => \"small\"", "_ => \"big\""], out = ["zero", "small", "big"];
      return "<ol class=\"an-rows\">" + A.map(function (a, i) {
        return "<li" + (i === k ? " class=\"on\"" : "") + "><span>" + ANIM.H.esc(a) + "</span><span>" + (i < k ? "<span class=\"an-no\">✗</span> no match" : i === k ? "<span class=\"an-ok\">✓</span> first match" : "not checked") + "</span></li>";
      }).join("") + "</ol><p class=\"an-res\">size = \"" + out[k] + "\"</p>";
    }
  }
});
