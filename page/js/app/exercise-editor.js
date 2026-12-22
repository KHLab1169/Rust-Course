/* Each exercise's editor and feedback: Run and Submit (doRun), the console for programs that
   ask for input, style notes, the TA's review and Ask (doReview, doAsk), and refreshItem(), which
   redraws one lesson. Part of the app's shared scope: course.json sets the order. */
/* ================= editor + feedback in each exercise ================= */
var RUNOUT = {}; // eid -> {out, err, tests, ta, busy}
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
  var ph = isRs
    ? "Paste your finished code from your IDE here, or write it here and test it in the Playground." +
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
  out +=
    '<div class="ed-act">' +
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
      '<p class="note" style="margin:0">Test in your IDE or the Playground; nothing is graded until you submit. In the Playground, Run runs main; for #[test] functions choose Test from the menu next to Run (in your IDE: cargo test).</p>';
  if (r.busy) out += '<p class="note">' + esc(r.busy) + "</p>";
  if (r.err)
    out +=
      '<div class="tests"><p class="sublbl">Test results</p><pre class="tdet">' +
      esc(r.err) +
      "</pre>" +
      (r.errline
        ? '<button class="btn small" data-act="gotoline" data-id="' +
          e.id +
          '" data-v="' +
          r.errline +
          '">Go to line ' +
          r.errline +
          "</button>"
        : "") +
      "</div>";
  out += rsTestsBlock(e, r);
  out += hintOffer(e);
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
  var b = ev.target.closest && ev.target.closest('[data-act="copytests"],[data-act="gotoline"]');
  if (!b) return;
  var id = b.dataset.id;
  if (b.dataset.act === "gotoline") {
    if (typeof gotoLine === "function") gotoLine(id, Number(b.dataset.v));
    return;
  }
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
function consoleHtml(cn, eid) {
  // cn.out holds prompts, echoed answers and printed output; answers are highlighted
  var txt = cn.out || "",
    h = "",
    pos = 0;
  (cn.answers || []).forEach(function (a) {
    var needle = a + "\n",
      i = txt.indexOf(needle, pos);
    if (i < 0) return;
    h += esc(txt.slice(pos, i)) + '<span class="ans">' + esc(a) + "</span>\n";
    pos = i + needle.length;
  });
  h += esc(txt.slice(pos));
  if (cn.waiting)
    h +=
      '<input class="con-in" data-conin="' +
      eid +
      '" aria-label="Your answer" autocomplete="off" spellcheck="false" placeholder="type, then Enter">';
  else if (cn.err)
    h += (txt && !/\n$/.test(txt) ? "\n" : "") + '<span class="err">' + esc(cn.err) + "</span>";
  else if (cn.done && !txt) h += '<span class="dim">(no output: use print() to show results)</span>';
  return h;
}
async function consoleRun(eid, code) {
  var r = RUNOUT[eid],
    cn = r.con;
  var stdin = cn.answers.length ? cn.answers.join("\n") + "\n" : "";
  var rr = await pyCall({ type: "run", code: code, stdin: stdin }, 10000);
  cn.waiting = false;
  cn.done = false;
  cn.err = "";
  if (rr.timeout) {
    cn.out = "";
    cn.err = "Stopped after 10 seconds. Check for an infinite loop.";
    cn.done = true;
    return;
  }
  if (rr.error) {
    cn.err = rr.error;
    cn.done = true;
    return;
  }
  var o = JSON.parse(rr.result);
  cn.out = o.out || "";
  if (o.err && o.err.indexOf("EOFError: The program asked for more input") >= 0) {
    cn.waiting = true;
    return;
  }
  cn.err = o.err || "";
  cn.done = true;
}
async function answerConsole(eid, value) {
  var info = exInfo(eid),
    r = RUNOUT[eid];
  if (!info || !r || !r.con || !r.con.waiting) return;
  r.con.answers.push(value);
  r.busy = "Running...";
  refreshItem(info.it.id);
  var ta = document.getElementById("ed-" + eid);
  try {
    await consoleRun(eid, ta ? ta.value : editorCode(eid) || "");
  } catch (e) {
    r.con.err = "Python couldn't start in this view.";
    r.con.waiting = false;
  }
  r.busy = "";
  refreshItem(info.it.id);
  focusConsole(eid);
}
function focusConsole(eid) {
  var el = document.querySelector('[data-conin="' + eid + '"]');
  if (el) el.focus({ preventScroll: false });
}
async function doRun(eid, mode) {
  if (mode === "check") return rsCheck(eid);
  var info = exInfo(eid);
  if (!info) return;
  var ta = document.getElementById("ed-" + eid),
    code = ta ? ta.value : editorCode(eid) || "";
  var r = (RUNOUT[eid] = RUNOUT[eid] || {});
  var practising = practiceMode(eid);
  editorSave(eid, code);
  r.busy = PY_RUNNER.w
    ? mode === "check"
      ? "Checking..."
      : "Running..."
    : "Loading Python (first time only, about 14 MB)...";
  r.tests = mode === "check" ? null : r.tests;
  refreshItem(info.it.id);
  try {
    if (mode === "check") {
      var spec = GRADE[eid];
      var res = await pyCall(
        { type: "grade", code: code, spec: JSON.stringify({ main: !!spec.main, cases: spec.cases }) },
        20000,
      );
      r.busy = "";
      if (res.timeout) {
        r.tests = null;
        r.out = "";
        r.err = "Stopped after 20 seconds. Check for an infinite loop or an input() the tests didn't expect.";
      } else if (res.error) {
        r.err = res.error;
      } else {
        r.tests = JSON.parse(res.result);
        r.out = null;
        r.err = "";
        r.style = null;
        pyCall({ type: "style", code: code }, 8000).then(function (st) {
          try {
            r.style = st && st.result ? JSON.parse(st.result) : [];
          } catch (e) {
            r.style = [];
          }
          refreshItem(info.it.id);
        });
        var pass = r.tests.filter(function (x) {
          return x.ok;
        }).length;
        if (!practising || practising === "interview") logAttempt(eid, r.tests);
        if (practising === "bug" || practising === "tests") {
          practiceSubmitted(eid, practising, pass === r.tests.length);
        } else if (spec.partial) {
          toast(
            pass === r.tests.length
              ? "Basic checks passed. Finish with the checklist."
              : pass + " of " + r.tests.length + " basic checks passed.",
          );
          save();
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
          save();
        }
      }
    } else {
      r.con = { answers: [], out: "", waiting: false, done: false, err: "" };
      await consoleRun(eid, code);
      r.busy = "";
    }
  } catch (e) {
    r.busy = "";
    r.err = "Python couldn't start in this view. You can still copy the code into your own editor.";
    if (r.con) {
      r.con.err = r.err;
      r.con.waiting = false;
      r.con.done = true;
    }
    PY_RUNNER.failed = true;
  }
  refreshItem(info.it.id);
  if (r.con && r.con.waiting) focusConsole(eid);
}
document.addEventListener("keydown", function (e) {
  var el = e.target;
  if (!el || !el.dataset || !el.dataset.conin || e.key !== "Enter") return;
  e.preventDefault();
  answerConsole(el.dataset.conin, el.value);
});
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
