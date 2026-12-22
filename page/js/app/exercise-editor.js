/* Each exercise's editor and feedback: Run and Submit (doRun), what a run
   printed, style notes, the TA's review and Ask (doReview, doAsk), and refreshItem(), which
   redraws one lesson. Part of the app's shared scope: course.json sets the order. */
/* ================= editor + feedback in each exercise ================= */
var RUNOUT = {}; // eid -> {con, stdin, err, tests, ta, busy}
function playUrl(code) {
  return (
    "https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code=" +
    encodeURIComponent(code || "")
  );
}
/* Local Rust grader: the app's start.py answers api/rust when Rust is installed on this computer. */
var RSG = { ok: false, checked: false };
function rsProbe() {
  try {
    fetch("api/rust", { cache: "no-store" })
      .then(function (r) {
        return r.ok ? r.json() : null;
      })
      .then(function (j) {
        RSG.checked = true;
        if (j && j.rust) {
          RSG.ok = true;
          RSG.version = j.version || "";
          RSG.clippy = !!j.clippy;
          render();
        }
      })
      .catch(function () {
        RSG.checked = true;
      });
  } catch (e) {
    RSG.checked = true;
  }
}
function rsWithTests(eid, code) {
  var g = GRADE[eid];
  if (!g) return code || "";
  if (g.play) return g.play + (code || "");
  return (code || "").replace(/\s+$/, "") + "\n" + g.tests;
}
function rsPost(path, body, ms) {
  var ctl = typeof AbortController !== "undefined" ? new AbortController() : null,
    t = ctl
      ? setTimeout(function () {
          ctl.abort();
        }, ms)
      : 0;
  return fetch(path, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(body),
    signal: ctl ? ctl.signal : undefined,
  }).then(function (r) {
    clearTimeout(t);
    if (!r.ok) throw new Error("status " + r.status);
    return r.json();
  });
}
async function rsCheck(eid) {
  var info = exInfo(eid);
  if (!info) return;
  var ta = document.getElementById("ed-" + eid),
    code = ta ? ta.value : editorCode(eid) || "";
  var r = (RUNOUT[eid] = RUNOUT[eid] || {}),
    spec = GRADE[eid];
  var practising = practiceMode(eid);
  editorSave(eid, code);
  r.busy = "Compiling and running the tests...";
  r.tests = null;
  r.err = "";
  r.style = null;
  refreshItem(info.it.id);
  try {
    var res = await rsPost("api/grade", { code: code, spec: spec }, 180000);
    r.busy = "";
    if (res.error && !res.tests) {
      r.err = res.error;
      r.errline = res.errline || 0;
    } else {
      r.tests = res.tests;
      r.err = "";
      rsPost("api/style", { code: code, spec: spec }, 120000)
        .then(function (st) {
          r.style = st && st.notes ? st.notes : [];
          refreshItem(info.it.id);
        })
        .catch(function () {
          r.style = null;
        });
      var pass = r.tests.filter(function (x) {
        return x.ok;
      }).length;
      if (!practising || practising === "interview") logAttempt(eid, r.tests);
      if (practising === "bug" || practising === "tests") {
        practiceSubmitted(eid, practising, pass === r.tests.length);
      } else if (spec.partial) {
        // Only basic checks: the checklist decides when the exercise is done.
        toast(
          pass === r.tests.length
            ? "Basic checks passed. Finish with the checklist."
            : pass + " of " + r.tests.length + " basic checks passed.",
        );
      } else {
        PROGRESS.auto = PROGRESS.auto || {};
        var prev = PROGRESS.auto[eid];
        PROGRESS.auto[eid] = { p: Math.max(pass, prev ? prev.p : 0), t: r.tests.length, at: today() };
        if (pass === r.tests.length) {
          // A first solution in an interview is the learner's answer from now on.
          if (practising === "interview" && (!PROGRESS.ex[eid] || REVIEW[eid])) codeSave(eid, code);
          if (!PROGRESS.ex[eid]) {
            PROGRESS.ex[eid] = today();
            countActivity(1);
          }
          toast("All tests passed. Exercise ticked off.");
          xrPassed(eid);
          if (REVIEW[eid])
            setTimeout(function () {
              finishReview(eid);
            }, 50);
        }
      }
      save();
    }
  } catch (e) {
    r.busy = "";
    r.err =
      "The local grader didn't answer. Make sure the course was started with its start script and that Rust is installed (rustc --version in a terminal).";
  }
  refreshItem(info.it.id);
}
function styleBlock(r) {
  if (!r.style) return "";
  if (!r.style.length)
    return '<div class="stylen ok"><p class="sublbl">Style notes (not graded)</p><p class="note">No style notes: Clippy and the compiler are happy.</p></div>';
  return (
    '<div class="stylen"><p class="sublbl">Style notes (not graded)</p><ul>' +
    r.style
      .map(function (n) {
        return '<li><span class="ln">line ' + n.line + "</span>" + esc(n.msg) + "</li>";
      })
      .join("") +
    '</ul><p class="note">These come from Clippy and the compiler\'s warnings. They never change your grade; fix them when it helps readability.</p></div>'
  );
}
function rsTestsBlock(e, r) {
  if (!r.tests) return "";
  var pass = r.tests.filter(function (x) {
      return x.ok;
    }).length,
    partial = !!(GRADE[e.id] && GRADE[e.id].partial),
    allok = pass === r.tests.length && !partial;
  return (
    '<div class="tests' +
    (allok ? " allok" : "") +
    '"><p class="sublbl">Test results</p>' +
    (allok
      ? '<div class="win"><span class="winmark" aria-hidden="true"></span><div><b>' +
        (pass === 1 ? "Test passed" : "All " + pass + " tests passed") +
        '</b><span>Exercise complete. Your answer is saved.</span></div><button class="btn small" data-act="nextex" data-id="' +
        e.id +
        '">' +
        (nextExId(e.id) ? "Next exercise" : "Finish the lesson") +
        "</button></div>"
      : "<p><b>" +
        pass +
        " of " +
        r.tests.length +
        (partial ? " basic checks passed" : " tests passed") +
        "</b>" +
        (partial && pass === r.tests.length ? ". Now finish the checklist." : "") +
        "</p>") +
    "<ul>" +
    r.tests
      .map(function (x) {
        return (
          '<li class="' +
          (x.ok ? "ok" : "no") +
          '"><span>' +
          (x.ok ? "✓" : "✗") +
          "</span><div><b>" +
          esc(x.name) +
          "</b>" +
          (x.ok
            ? ""
            : "<pre>" +
              esc(x.msg) +
              "</pre>" +
              (x.detail && x.detail.length
                ? '<pre class="tdet">' + esc(x.detail.join("\n")) + "</pre>"
                : "")) +
          "</div></li>"
        );
      })
      .join("") +
    "</ul>" +
    styleBlock(r) +
    "</div>"
  );
}
function editorBlock(i, e) {
  var c = exerciseContent(i.id, e.id) || {},
    lang = c.lang || "rust",
    isRs = lang === "rust",
    g = GRADE[e.id];
  if (!isRs && !taAvailable()) return "";
  var r = RUNOUT[e.id] || {},
    val = editorCode(e.id) != null ? editorCode(e.id) : g && g.starter ? g.starter : "";
  var canGrade = g && RSG.ok;
  // Not where the answer is only tests: they call code the learner doesn't have.
  var canRun = isRs && RSG.ok && !(g && g.mutation);
  var ph = isRs
    ? (canRun
        ? "Write your code here, or paste it from your IDE. Run shows what it prints."
        : "Paste your finished code from your IDE here, or write it here and test it in the Playground.") +
      (taAvailable() ? " Submit it to the TA for a grade." : canGrade ? " Run tests to grade it." : "")
    : "Paste your work here (commands, Cargo.toml, a written answer) for TA feedback.";
  var out =
    '<div class="ed" data-ed="' +
    e.id +
    '"><div class="ed-h"><span class="lbl">' +
    (isRs ? "Your code" : "Your work") +
    "</span>" +
    (g
      ? '<span class="note">' +
        (g.mutation
          ? "You write the tests"
          : g.partial
            ? "Basic checks: " + g.cases.length
            : "Autograded: " + g.cases.length + " tests") +
        "</span>"
      : "") +
    (PROGRESS.ta && PROGRESS.ta[e.id]
      ? '<span class="note">TA score: ' + PROGRESS.ta[e.id].score + "</span>"
      : "") +
    "</div>" +
    '<textarea class="code-ed" id="ed-' +
    e.id +
    '" data-lang="' +
    lang +
    '" data-code="' +
    e.id +
    '" spellcheck="false" autocapitalize="off" autocomplete="off" placeholder="' +
    esc(ph) +
    '">' +
    esc(val) +
    "</textarea>";
  if (canRun) out += inputBlock(e, r, val);
  out +=
    '<div class="ed-act">' +
    (canRun
      ? '<button type="button" class="btn small" data-act="run" data-id="' +
        e.id +
        '" title="Compile and run your code on this computer (Ctrl+Enter). Nothing is graded."' +
        (r.busy ? " disabled" : "") +
        ">Run</button>"
      : "") +
    (isRs
      ? '<a class="btn small" id="pl-' +
        e.id +
        '" href="' +
        esc(playUrl(g ? rsWithTests(e.id, val) : val)) +
        '" target="_blank" rel="noopener" title="' +
        (g
          ? "Opens your code with the tests attached. Choose Test next to Run."
          : "Try your code. Nothing is graded.") +
        '">' +
        (g ? "Test in Playground" : "Test in Rust Playground") +
        "</a>"
      : "") +
    (g && !g.mutation
      ? '<button class="btn small" data-act="copytests" data-id="' +
        e.id +
        '" title="Copy the test module to paste under your code in your IDE, then run cargo test">Copy tests</button>'
      : "") +
    '<span class="sub">' +
    (canGrade
      ? '<button class="btn small primary" data-act="check" data-id="' +
        e.id +
        '" title="' +
        (g.partial
          ? "Check the basics. This does not grade the whole task. (Ctrl+Shift+Enter)"
          : "Compile with your Rust and run the tests (Ctrl+Shift+Enter)") +
        '"' +
        (r.busy ? " disabled" : "") +
        ">" +
        (g.partial ? "Run basic checks" : "Run tests") +
        "</button>"
      : "") +
    (taAvailable()
      ? '<button class="btn small' +
        (canGrade ? "" : " primary") +
        '" data-act="tareview" data-id="' +
        e.id +
        '" title="The TA grades your answer"' +
        (r.taBusy ? " disabled" : "") +
        ">Submit to TA</button>"
      : "") +
    "</span></div>";
  if (g)
    out +=
      '<p class="note" style="margin:0">' +
      (canGrade
        ? (g.partial ? "Run basic checks" : "Run tests") +
          " compiles your code with " +
          esc(RSG.version || "your Rust") +
          " on this computer and runs " +
          (g.mutation ? "your tests against the real code and each planted bug" : "the hidden tests") +
          "; Clippy adds style notes." +
          (g.partial ? " The checks cover part of the task; the checklist covers the rest." : "")
        : "Tests run automatically in the app on your computer when Rust is installed. Here, Test in Playground opens your code with the tests attached: choose <b>Test</b> next to Run, then " +
          (g.partial ? "finish the checklist" : "tick the exercise") +
          " when they pass. In your IDE, paste the tests under your code and run cargo test.") +
      "</p>";
  else if (isRs)
    out +=
      '<p class="note" style="margin:0">' +
      (canRun
        ? "Run compiles your code with your Rust on this computer and shows what it prints. Without a main it runs your #[test] functions."
        : "Test in your IDE or the Playground; nothing is graded until you submit. In the Playground, Run runs main; for #[test] functions choose Test from the menu next to Run (in your IDE: cargo test).") +
      "</p>";
  if (r.busy) out += '<p class="note">' + esc(r.busy) + "</p>";
  out += consoleBlock(e, r);
  if (r.err)
    out +=
      '<div class="tests"><p class="sublbl">Test results</p><pre class="tdet">' +
      esc(r.err) +
      "</pre>" +
      goToLineButton(e, r.errline) +
      "</div>";
  out += rsTestsBlock(e, r);
  if (r.ta) {
    var t = r.ta,
      rb = t.rubric || {};
    out +=
      '<div class="tafb"><div class="ta-h"><b>TA review</b><span class="ta-score">' +
      esc(String(t.score)) +
      "/100</span></div>" +
      '<div class="rub">' +
      ["correctness", "readability", "robustness", "idiomatic"]
        .map(function (k) {
          return "<span>" + k + " <b>" + (rb[k] != null ? rb[k] : "-") + "/5</b></span>";
        })
        .join("") +
      "</div>" +
      (t.summary ? "<p>" + esc(t.summary) + "</p>" : "") +
      (t.strengths && t.strengths.length
        ? '<p class="lbl">Strengths</p><ul>' +
          t.strengths
            .map(function (s) {
              return "<li>" + esc(s) + "</li>";
            })
            .join("") +
          "</ul>"
        : "") +
      (t.improvements && t.improvements.length
        ? '<p class="lbl">To improve</p><ul>' +
          t.improvements
            .map(function (s) {
              return "<li>" + esc(s) + "</li>";
            })
            .join("") +
          "</ul>"
        : "") +
      (t.next_step ? "<p><b>Next step:</b> " + esc(t.next_step) + "</p>" : "") +
      "</div>";
  } else if (r.taBusy)
    out += '<p class="note">The TA is reading your work. This can take up to a minute.</p>';
  else if (r.taErr) out += '<p class="note">' + esc(r.taErr) + "</p>";
  return out + "</div>";
}
document.addEventListener("click", function (ev) {
  var b = ev.target.closest && ev.target.closest('[data-act="copytests"]');
  if (!b) return;
  var id = b.dataset.id;
  var g = GRADE[id];
  if (!g) return;
  var text = g.tests;
  try {
    navigator.clipboard.writeText(text).then(
      function () {
        toast("Tests copied. Paste them under your code and run cargo test.");
      },
      function () {
        toast("Copy didn't work here. Open the Playground link instead.");
      },
    );
  } catch (e) {
    toast("Copy didn't work here. Open the Playground link instead.");
  }
});
setTimeout(rsProbe, 0);
function promptHtml(p) {
  if (p.indexOf("\n") < 0) return '<p class="p">' + esc(p) + "</p>";
  return (
    '<div class="p spec">' +
    p
      .split(/\n\n+/)
      .map(function (b) {
        var ls = b.split("\n"),
          head = "";
        if (/^[A-Z][^:]{2,60}:$/.test(ls[0])) {
          head = '<p class="spech">' + esc(ls[0].slice(0, -1)) + "</p>";
          ls = ls.slice(1);
        }
        if (
          ls.length &&
          ls.every(function (l) {
            return /^- /.test(l);
          })
        )
          return (
            head +
            "<ul>" +
            ls
              .map(function (l) {
                return "<li>" + inlineMarkdown(l.slice(2)) + "</li>";
              })
              .join("") +
            "</ul>"
          );
        var m = /^([A-Z][A-Za-z ]{2,40}): (.*)$/.exec(ls.join(" "));
        if (m && !head) return "<p><b>" + esc(m[1]) + ":</b> " + inlineMarkdown(m[2]) + "</p>";
        return head + (ls.length ? "<p>" + inlineMarkdown(ls.join(" ")) + "</p>" : "");
      })
      .join("") +
    "</div>"
  );
}
function askBlock(i) {
  if (!taAvailable()) return stuckBlock(i);
  var ch = taChats[i.id] || { turns: [] };
  var msgs =
    ch.turns
      .map(function (t) {
        return (
          '<div class="msg ' +
          t.role +
          '">' +
          (t.role === "user" ? "<b>You</b>" : "<b>TA</b>") +
          '<div class="mt">' +
          esc(t.content) +
          "</div></div>"
        );
      })
      .join("") +
    (ch.busy
      ? '<div class="msg assistant"><b>TA</b><div class="mt" id="ta-live-' +
        i.id +
        '">' +
        esc(ch.live || "Thinking...") +
        "</div></div>"
      : "") +
    (ch.err ? '<p class="note">' + esc(ch.err) + "</p>" : "");
  return (
    '<section class="ask"><h4 class="lbl" style="margin:0">Ask the TA about this lesson' +
    (typeof TA_LOCAL !== "undefined" && TA_LOCAL
      ? ' <span class="note">(answered by ' + esc(TA_LOCAL) + " on this computer)</span>"
      : "") +
    "</h4>" +
    (msgs ? '<div class="msgs">' + msgs + "</div>" : "") +
    '<div class="askrow"><textarea id="ask-' +
    i.id +
    '" data-ask="' +
    i.id +
    '" placeholder="For example: why does the compiler say this value was moved?"></textarea>' +
    (ch.busy
      ? '<button class="btn small" data-act="askstop" data-id="' + i.id + '">Stop</button>'
      : '<button class="btn small primary" data-act="ask" data-id="' + i.id + '">Ask</button>') +
    "</div></section>"
  );
}
function refreshItem(lid) {
  var body = document.querySelector('[data-body="' + lid + '"]');
  var it = ITEMS.find(function (i) {
    return i.id === lid;
  });
  if (body && it) {
    var y = window.scrollY,
      focusId = document.activeElement && document.activeElement.id;
    body.innerHTML = itemBody(it);
    highlight(body.closest("details") || body);
    window.scrollTo(0, y);
    if (focusId) {
      var f = document.getElementById(focusId);
      if (f) f.focus();
    }
    var m = TRACK1_MODULES.find(function (x) {
      return x.items.indexOf(it) >= 0;
    });
    var ps = m && document.querySelector('details.mod[data-mod="' + m.id + '"] .mpts');
    if (ps) {
      var mp = modPoints(m);
      ps.textContent = mp.got + "/" + mp.tot + " pts";
    }
  } else render();
}
// Run: the learner's program, compiled and run on this computer. Nothing is graded.
async function rsRun(eid) {
  var info = exInfo(eid);
  if (!info) return;
  var ta = document.getElementById("ed-" + eid),
    code = ta ? ta.value : editorCode(eid) || "";
  var r = (RUNOUT[eid] = RUNOUT[eid] || {});
  editorSave(eid, code);
  r.busy = "Compiling and running...";
  r.con = null;
  refreshItem(info.it.id);
  try {
    var res = await rsPost("api/run", { code: code, stdin: r.stdin || "" }, 180000);
    r.con = { out: res.stdout || "", err: res.error || res.stderr || "", line: res.errline || 0 };
    if (!res.error && res.code > 0) r.con.exit = res.code;
  } catch (e) {
    r.con = { out: "", err: "The course app didn't answer. Is start.py still running?", line: 0 };
  }
  r.busy = "";
  refreshItem(info.it.id);
}
function doRun(eid, mode) {
  return mode === "check" ? rsCheck(eid) : rsRun(eid);
}
// What the last Run printed.
function consoleBlock(e, r) {
  var con = r.con;
  if (!con) return "";
  var gap = con.out && con.err && !/\n$/.test(con.out) ? "\n" : "";
  return (
    '<div class="console" role="group" aria-label="Output"><div class="console-h"><span>Output' +
    (con.exit ? " &middot; stopped with exit code " + con.exit : "") +
    '</span><button type="button" data-act="conclear" data-id="' +
    e.id +
    '">Clear</button></div><pre>' +
    esc(con.out) +
    (con.err ? gap + '<span class="err">' + esc(con.err) + "</span>" : "") +
    (!con.out && !con.err
      ? '<span class="dim">(It ran and printed nothing. println! shows results.)</span>'
      : "") +
    "</pre></div>" +
    goToLineButton(e, con.line)
  );
}
function goToLineButton(e, line) {
  return line
    ? '<div class="row"><button type="button" class="btn small" data-act="gotoline" data-id="' +
        e.id +
        '" data-line="' +
        line +
        '">Go to line ' +
        line +
        "</button></div>"
    : "";
}
// For programs that read what someone types: all of it at once, before the run.
function inputBlock(e, r, code) {
  if (!/\bstdin\b/.test(code)) return "";
  return (
    '<div class="try-in"><label for="in-' +
    e.id +
    '">Input for Run: one line for each thing the program asks for</label><textarea class="try-stdin" id="in-' +
    e.id +
    '" data-stdin="' +
    e.id +
    '" rows="2" spellcheck="false">' +
    esc(r.stdin || "") +
    "</textarea></div>"
  );
}
async function doReview(eid) {
  var info = exInfo(eid);
  if (!info || !SAMPLE) return;
  var ta = document.getElementById("ed-" + eid),
    code = (ta ? ta.value : editorCode(eid) || "").trim();
  if (!code) {
    toast("Write or paste your answer first.");
    return;
  }
  editorSave(eid, code);
  var r = (RUNOUT[eid] = RUNOUT[eid] || {});
  var tests = r.tests
    ? r.tests.filter(function (x) {
        return x.ok;
      }).length +
      " of " +
      r.tests.length +
      " tests passed" +
      (r.tests.some(function (x) {
        return !x.ok;
      })
        ? " (failed: " +
          r.tests
            .filter(function (x) {
              return !x.ok;
            })
            .map(function (x) {
              return x.name;
            })
            .join(", ") +
          ")"
        : "")
    : "";
  r.taBusy = true;
  r.ta = null;
  r.taErr = "";
  refreshItem(info.it.id);
  try {
    var j = await SAMPLE.json(taReviewPrompt(info, code, tests), { modelTier: "default" });
    var sc = Math.max(0, Math.min(100, Math.round(Number(j && j.score) || 0)));
    j.score = sc;
    r.ta = j;
    PROGRESS.ta = PROGRESS.ta || {};
    var prev = PROGRESS.ta[eid];
    PROGRESS.ta[eid] = { score: Math.max(sc, prev ? prev.score : 0), last: sc, at: today() };
    save();
  } catch (e) {
    r.taErr = taErr(e);
  }
  r.taBusy = false;
  refreshItem(info.it.id);
}
async function doAsk(lid) {
  var it = ITEMS.find(function (i) {
    return i.id === lid;
  });
  if (!it || !SAMPLE) return;
  var box = document.getElementById("ask-" + lid),
    q = box ? box.value.trim() : "";
  if (!q) return;
  var ch = (taChats[lid] = taChats[lid] || { turns: [] });
  ch.turns.push({ role: "user", content: q });
  ch.busy = true;
  ch.live = "";
  ch.err = "";
  ch.ctl = new AbortController();
  refreshItem(lid);
  try {
    var hist = ch.turns.slice(-10);
    var res = await SAMPLE(taAskPrompt(it, hist), {
      cache: false,
      signal: ch.ctl.signal,
      modelTier: "default",
      onText: function (u) {
        ch.live = u.text;
        var el = document.getElementById("ta-live-" + lid);
        if (el) el.textContent = u.text;
      },
    });
    ch.turns.push({ role: "assistant", content: res.text });
  } catch (e) {
    if (e && e.text) ch.turns.push({ role: "assistant", content: e.text });
    ch.err = taErr(e);
  }
  ch.busy = false;
  ch.live = "";
  refreshItem(lid);
}
