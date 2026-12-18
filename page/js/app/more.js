var MORE_LANG = DERIVED.lang;
var MORE_TESTS_AFTER = DERIVED.tests_after;
/* More practice: Write the tests, Step through (Python), Listen, Interview mode.
   Runs inside the app's scope. MORE_LANG, MORE_TESTS_AFTER and (Python) MORE_TRACER are set by more_add.py. */
(function () {
  var PY = MORE_LANG === "py";
  function el(html) {
    var d = document.createElement("div");
    d.innerHTML = html.trim();
    return d.firstChild;
  }
  function setCode(eid, code) {
    var ta = document.getElementById("ed-" + eid);
    if (!ta) return;
    ta.value = code;
    CODE[eid] = code;
    if (typeof codeSave === "function") codeSave(eid, code);
    ta.dispatchEvent(new Event("input", { bubbles: true }));
  }
  function codeOf(eid) {
    var ta = document.getElementById("ed-" + eid);
    return ta ? ta.value : CODE[eid] || "";
  }
  var POS = null;
  function lpos(id) {
    if (!POS) {
      POS = {};
      var k = 0;
      TRACK1_MODULES.forEach(function (m) {
        m.items.forEach(function (it) {
          if (!(it.id in POS)) POS[it.id] = k++;
        });
      });
    }
    return id in POS ? POS[id] : -1;
  }
  function solution(eid) {
    var i = exInfo(eid);
    return (i && i.c && i.c.solution) || "";
  }

  /* ------------------------------------------------------------------ Write the tests */
  var WT = {},
    WPREV = {};
  function canWT(eid) {
    var g = GRADE[eid],
      i = exInfo(eid);
    if (!g || !g.mutants || !g.mutants.length || !i || !solution(eid)) return false;
    if (PY && g.main) return false;
    return lpos(i.it.id) >= lpos(MORE_TESTS_AFTER);
  }
  function fname(eid) {
    var sol = solution(eid),
      m = PY ? /^(?:def|class)\s+(\w+)/m.exec(sol) : /^\s*pub\s+fn\s+(\w+)|^\s*fn\s+(\w+)/m.exec(sol);
    return m ? m[1] || m[2] : PY ? "your_function" : "your_function";
  }
  function template(eid) {
    var f = fname(eid);
    if (PY)
      return (
        "# Write tests for " +
        f +
        ". They must pass on a correct answer\n# and fail on each buggy version. Plain asserts or test_ functions both work.\n\n" +
        "def test_basic():\n    assert " +
        f +
        "(...) == ...\n"
      );
    return (
      "#[cfg(test)]\nmod tests {\n    use super::*;\n\n    #[test]\n    fn basic() {\n        assert_eq!(" +
      f +
      "(...), ...);\n    }\n}\n"
    );
  }
  function wtNote(eid) {
    var n = GRADE[eid].mutants.length;
    return el(
      '<div class="wt-note" role="status"><b>Testing practice.</b> Write tests for <code>' +
        esc(fname(eid)) +
        "</code>. They must pass on a correct answer and fail on each of the " +
        n +
        " buggy version" +
        (n > 1 ? "s" : "") +
        ' hidden behind this exercise. <div class="row"><button type="button" class="btn small primary" data-act="wtcheck" data-id="' +
        eid +
        '">Check my tests</button></div><div class="wt-res"></div></div>',
    );
  }
  function decorateWT(root) {
    (root || document).querySelectorAll(".ed[data-ed]").forEach(function (box) {
      var eid = box.dataset.ed;
      if (box.querySelector(".wt-btn") || !canWT(eid)) return;
      var head = box.querySelector(".ed-h");
      if (!head) return;
      var b = document.createElement("button");
      b.type = "button";
      b.className = "linkbtn wt-btn";
      b.dataset.id = eid;
      b.dataset.act = WT[eid] ? "wtoff" : "wton";
      b.textContent = WT[eid]
        ? "Back to my code"
        : PROGRESS.wt && PROGRESS.wt[eid]
          ? "Write the tests ✓"
          : "Write the tests";
      head.appendChild(b);
      if (WT[eid]) {
        box.classList.add("wt-mode");
        if (!box.querySelector(".wt-note")) box.insertBefore(wtNote(eid), head.nextSibling);
      }
    });
  }
  function lineDiff(a, b) {
    var x = a.replace(/\s+$/, "").split("\n"),
      y = b.replace(/\s+$/, "").split("\n"),
      i = 0,
      j;
    while (i < x.length && i < y.length && x[i] === y[i]) i++;
    var ex = x.length - 1,
      ey = y.length - 1;
    while (ex >= i && ey >= i && x[ex] === y[ey]) {
      ex--;
      ey--;
    }
    var out = [];
    for (j = i; j <= ex && out.length < 4; j++) out.push("- " + x[j]);
    for (j = i; j <= ey && out.length < 8; j++) out.push("+ " + y[j]);
    return { line: i + 1, text: out.join("\n") };
  }
  function wtShow(eid, rows, msg) {
    var box = document.querySelector('.ed[data-ed="' + eid + '"] .wt-res');
    if (!box) return;
    if (msg) {
      box.innerHTML = '<p class="note">' + esc(msg) + "</p>";
      return;
    }
    var all = rows.every(function (r) {
      return r.ok;
    });
    box.innerHTML =
      '<ul class="wt-list">' +
      rows
        .map(function (r, k) {
          return (
            '<li class="' +
            (r.ok ? "ok" : "bad") +
            '"><span class="mk" aria-hidden="true">' +
            (r.ok ? "✓" : "✗") +
            "</span><span>" +
            esc(r.name) +
            (r.msg ? '<span class="why">' + esc(r.msg) + "</span>" : "") +
            (r.diff
              ? ' <button type="button" class="linkbtn" data-act="wtdiff" data-id="' +
                eid +
                '" data-k="' +
                k +
                '">Show what this bug changed</button><pre class="wt-diff" hidden>line ' +
                r.diff.line +
                "\n" +
                esc(r.diff.text) +
                "</pre>"
              : "") +
            "</span></li>"
          );
        })
        .join("") +
      "</ul>" +
      (all ? '<p class="wt-win">Every bug caught. Your tests do their job.</p>' : "");
    if (all) {
      PROGRESS.wt = PROGRESS.wt || {};
      if (!PROGRESS.wt[eid]) {
        PROGRESS.wt[eid] = today();
        save();
      }
      toast("Every bug caught. Your tests do their job.");
    }
  }
  var PYRUN =
    "\n\n_tests = [_v for _k, _v in list(globals().items()) if _k.startswith('test') and callable(_v)]\nfor _t in _tests:\n    _t()\n";
  function wtCheckPy(eid, tests) {
    var g = GRADE[eid],
      targets = [solution(eid)].concat(g.mutants),
      rows = [],
      k = 0;
    if (!/\bassert\b/.test(tests))
      return wtShow(eid, null, "Add at least one assert, for example: assert " + fname(eid) + "(...) == ...");
    wtShow(eid, null, "Running your tests on the correct answer…");
    function next() {
      if (k >= targets.length) return wtShow(eid, rows);
      var code = targets[k],
        idx = k;
      pyCall(
        {
          type: "grade",
          code: code,
          spec: JSON.stringify({ main: false, cases: [{ name: "t", check: tests + PYRUN }] }),
        },
        20000,
      )
        .then(function (res) {
          var ok = false,
            msg;
          if (res.timeout) {
            ok = false;
            msg = "stopped after 20 seconds";
          } else {
            try {
              var r = JSON.parse(res.result)[0];
              ok = r.ok;
              msg = r.msg || "";
            } catch (e) {
              msg = res.error || "could not run";
            }
          }
          if (idx === 0) {
            rows.push({
              name: "Your tests pass on the correct answer",
              ok: ok,
              msg: ok
                ? ""
                : "A test fails on the correct answer, so it expects the wrong thing. " +
                  msg.split("\n").slice(-2).join(" "),
            });
            if (!ok) return wtShow(eid, rows);
          } else {
            var caught = !ok || res.timeout;
            rows.push({
              name: "Catches buggy version " + idx,
              ok: caught,
              msg: caught ? "" : "All your tests still pass with this bug.",
              diff: caught ? null : lineDiff(targets[0], code),
            });
          }
          k++;
          wtShow(eid, null, "Running your tests on buggy version " + k + " of " + (targets.length - 1) + "…");
          next();
        })
        .catch(function (e) {
          wtShow(eid, null, "Could not run the tests: " + e);
        });
    }
    next();
  }
  function wtCheckRs(eid, tests) {
    var g = GRADE[eid],
      muts = g.mutants;
    if (!/#\[test\]/.test(tests))
      return wtShow(eid, null, "Write at least one #[test] function inside the tests module.");
    wtShow(
      eid,
      null,
      "Compiling your tests against the correct answer and " +
        muts.length +
        " buggy versions… (this takes a little while)",
    );
    var spec = {
      mutation: {
        impl: solution(eid),
        mutants: muts.map(function (m) {
          return { code: m };
        }),
      },
      cases: [{ name: "Your tests pass on the correct answer" }].concat(
        muts.map(function (m, i) {
          return { name: "Catches buggy version " + (i + 1) };
        }),
      ),
    };
    rsPost("api/grade", { code: tests, spec: spec }, 300000)
      .then(function (res) {
        if (res.error && !res.tests) return wtShow(eid, null, res.error);
        wtShow(
          eid,
          res.tests.map(function (t, i) {
            return {
              name: t.name,
              ok: t.ok,
              msg: t.msg ? t.msg + (t.detail && t.detail.length ? " " + t.detail.join(" ") : "") : "",
              diff: i && !t.ok ? lineDiff(solution(eid), muts[i - 1]) : null,
            };
          }),
        );
      })
      .catch(function () {
        wtShow(
          eid,
          null,
          "Checking Rust tests needs the course running on your computer (python3 start.py), where Rust compiles them.",
        );
      });
  }
  document.addEventListener(
    "click",
    function (e) {
      var b = e.target.closest && e.target.closest('[data-act^="wt"]');
      if (!b) return;
      var eid = b.dataset.id,
        a = b.dataset.act,
        box = b.closest(".ed") || document.querySelector('.ed[data-ed="' + eid + '"]');
      if (a === "wton") {
        WPREV[eid] = codeOf(eid);
        WT[eid] = 1;
        PROGRESS.wtc = PROGRESS.wtc || {};
        setCode(eid, PROGRESS.wtc[eid] || template(eid));
        box.classList.add("wt-mode");
        if (!box.querySelector(".wt-note"))
          box.insertBefore(wtNote(eid), box.querySelector(".ed-h").nextSibling);
        b.dataset.act = "wtoff";
        b.textContent = "Back to my code";
      } else if (a === "wtoff") {
        PROGRESS.wtc = PROGRESS.wtc || {};
        PROGRESS.wtc[eid] = codeOf(eid);
        save();
        delete WT[eid];
        setCode(eid, WPREV[eid] != null ? WPREV[eid] : GRADE[eid].starter || "");
        box.classList.remove("wt-mode");
        var n = box.querySelector(".wt-note");
        if (n) n.remove();
        b.dataset.act = "wton";
        b.textContent = PROGRESS.wt && PROGRESS.wt[eid] ? "Write the tests ✓" : "Write the tests";
      } else if (a === "wtcheck") {
        var t = codeOf(eid);
        PROGRESS.wtc = PROGRESS.wtc || {};
        PROGRESS.wtc[eid] = t;
        save();
        (PY ? wtCheckPy : wtCheckRs)(eid, t);
      } else if (a === "wtdiff") {
        var pre = b.nextElementSibling;
        if (pre) {
          pre.hidden = !pre.hidden;
          b.textContent = pre.hidden ? "Show what this bug changed" : "Hide the change";
        }
      }
    },
    true,
  );

  /* ------------------------------------------------------------------ Step through (Python) */
  var ST = {};
  function decorateStep(root) {
    if (!PY) return;
    (root || document).querySelectorAll(".ed[data-ed]").forEach(function (box) {
      var act = box.querySelector(".ed-act");
      if (!act || act.querySelector(".step-btn")) return;
      var b = document.createElement("button");
      b.type = "button";
      b.className = "btn small step-btn";
      b.dataset.act = "stepgo";
      b.dataset.id = box.dataset.ed;
      b.textContent = "Step through";
      b.title = "Run your code one line at a time and watch the variables";
      var run = act.querySelector('[data-act="run"]');
      if (run && run.nextSibling) act.insertBefore(b, run.nextSibling);
      else act.appendChild(b);
    });
  }
  function stdinFor(eid) {
    var g = GRADE[eid];
    if (!g || !g.cases) return "";
    for (var i = 0; i < g.cases.length; i++)
      if (g.cases[i].stdin) return g.cases[i].stdin.replace(/\n+$/, "");
    return "";
  }
  function stepPanel(eid) {
    var box = document.querySelector('.ed[data-ed="' + eid + '"]');
    if (!box) return null;
    var p = box.querySelector(".step");
    if (p) return p;
    p = el(
      '<section class="step" aria-label="Step through"><div class="step-h"><b>Step through</b><span class="step-n"></span><span class="grow"></span>' +
        '<button type="button" class="btn small" data-act="stepx" data-d="first" aria-label="First step">⏮</button>' +
        '<button type="button" class="btn small" data-act="stepx" data-d="-1" aria-label="Back one step">◀ Back</button>' +
        '<button type="button" class="btn small primary" data-act="stepx" data-d="1" aria-label="Next step">Next ▶</button>' +
        '<button type="button" class="btn small" data-act="stepx" data-d="last" aria-label="Last step">⏭</button>' +
        '<button type="button" class="linkbtn" data-act="stepclose">Close</button></div>' +
        '<input type="range" class="step-r" min="0" value="0" aria-label="Step">' +
        '<div class="step-in" hidden><label>Typed input, one line each <textarea rows="2"></textarea></label><button type="button" class="btn small" data-act="stepgo" data-id="' +
        eid +
        '">Run again</button></div>' +
        '<div class="step-g"><ol class="step-code"></ol><div class="step-mem"><div class="step-frames"></div><div class="step-heap"></div><svg class="step-arrows" aria-hidden="true"></svg></div></div>' +
        '<p class="step-ev"></p><div class="step-out"><p class="sublbl">Printed so far</p><pre></pre></div></section>',
    );
    p.dataset.id = eid;
    var act = box.querySelector(".ed-act");
    box.insertBefore(p, act ? act.nextSibling : null);
    p.querySelector(".step-r").addEventListener("input", function () {
      ST[eid].i = +this.value;
      stepDraw(eid);
    });
    p.addEventListener("keydown", function (e) {
      if (e.key === "ArrowRight" || e.key === "ArrowLeft") {
        e.preventDefault();
        stepMove(eid, e.key === "ArrowRight" ? 1 : -1);
      }
    });
    return p;
  }
  function stepGo(eid) {
    var p = stepPanel(eid);
    if (!p) return;
    var code = codeOf(eid),
      ta = p.querySelector(".step-in textarea");
    var usesInput = /\binput\s*\(/.test(code);
    p.querySelector(".step-in").hidden = !usesInput;
    if (usesInput && ST[eid] == null && !ta.value) ta.value = stdinFor(eid);
    p.querySelector(".step-ev").textContent = "Running your code…";
    var prog =
      MORE_TRACER +
      "\nimport json as _sj\nprint('@@TRACE@@' + _sj.dumps(trace(" +
      JSON.stringify(code) +
      ", " +
      JSON.stringify(usesInput ? ta.value : "") +
      ")))";
    pyCall({ type: "run", code: prog, stdin: "" }, 20000).then(function (res) {
      try {
        var o = JSON.parse(res.result),
          out = o.out || "",
          k = out.lastIndexOf("@@TRACE@@");
        if (k < 0) throw new Error(o.err || "no trace");
        var t = JSON.parse(out.slice(k + 9));
        ST[eid] = { t: t, i: 0, code: code.split("\n") };
        p.querySelector(".step-r").max = Math.max(0, t.steps.length - 1);
        stepDraw(eid);
        p.querySelector('[data-d="1"]').focus();
      } catch (e) {
        p.querySelector(".step-ev").textContent = "Couldn't step through this code: " + (e.message || e);
      }
    });
  }
  function stepMove(eid, d) {
    var s = ST[eid];
    if (!s) return;
    var n = s.t.steps.length;
    s.i = d === "first" ? 0 : d === "last" ? n - 1 : Math.max(0, Math.min(n - 1, s.i + d));
    stepDraw(eid);
  }
  function val(v, eid) {
    if (!v) return "";
    if (v.r) return '<span class="stptr" data-ref="' + v.r + '" title="points to an object">●</span>';
    return '<span class="stpv">' + esc(v.p) + "</span>";
  }
  function stepDraw(eid) {
    var s = ST[eid],
      p = document.querySelector('.step[data-id="' + eid + '"]');
    if (!s || !p) return;
    var t = s.t,
      n = t.steps.length,
      st = t.steps[s.i],
      prev = s.i > 0 ? t.steps[s.i - 1] : null;
    p.querySelector(".step-r").value = s.i;
    p.querySelector(".step-n").textContent = n
      ? "Step " + (s.i + 1) + " of " + n + (t.truncated ? " (stopped at " + n + ")" : "")
      : "";
    var cur = st ? st.line : t.errline,
      last = s.i === n - 1;
    p.querySelector(".step-code").innerHTML = s.code
      .map(function (l, k) {
        var ln = k + 1,
          cls = ln === cur ? (last && t.error ? "err" : "cur") : prev && ln === prev.line ? "prev" : "";
        return (
          '<li class="' +
          cls +
          '"><span class="ar" aria-hidden="true">' +
          (cls === "cur" || cls === "err" ? "▶" : "") +
          "</span><code>" +
          esc(l || " ") +
          "</code></li>"
        );
      })
      .join("");
    var ev = !st
      ? t.error || "Nothing ran."
      : st.event === "return"
        ? st.frames.length > 1
          ? st.frames[st.frames.length - 1].name + " returns " + (st.ret && st.ret.p ? st.ret.p : "a value")
          : "The program ends."
        : "Line " + st.line + " runs next.";
    if (last && t.error) ev = t.error + (t.errline ? " (line " + t.errline + ")" : "");
    var evp = p.querySelector(".step-ev");
    evp.textContent = ev;
    evp.classList.toggle("bad", !!(last && t.error));
    var fr = p.querySelector(".step-frames"),
      hp = p.querySelector(".step-heap");
    fr.innerHTML = st
      ? st.frames
          .map(function (f, k) {
            return (
              '<div class="stfr' +
              (k === st.frames.length - 1 ? " stcur" : "") +
              '"><p class="stfrn">' +
              esc(f.name) +
              "</p>" +
              (f.vars.length
                ? "<table>" +
                  f.vars
                    .map(function (v) {
                      return "<tr><th>" + esc(v[0]) + "</th><td>" + val(v[1], eid) + "</td></tr>";
                    })
                    .join("") +
                  "</table>"
                : '<p class="muted">no variables yet</p>') +
              "</div>"
            );
          })
          .join("")
      : "";
    var ids = st ? Object.keys(st.heap) : [];
    hp.innerHTML = ids.length
      ? '<p class="stfrn">Objects</p>' +
        ids
          .map(function (id) {
            var o = st.heap[id],
              body;
            if (o.items)
              body =
                '<div class="stcells">' +
                o.items
                  .map(function (x, k) {
                    return '<span class="stcell"><small>' + k + "</small>" + val(x, eid) + "</span>";
                  })
                  .join("") +
                (o.more ? '<span class="stcell">+' + o.more + "</span>" : "") +
                (o.items.length ? "" : '<span class="muted">empty</span>') +
                "</div>";
            else if (o.kv)
              body =
                "<table>" +
                o.kv
                  .map(function (kv) {
                    return "<tr><th>" + val(kv[0], eid) + "</th><td>" + val(kv[1], eid) + "</td></tr>";
                  })
                  .join("") +
                "</table>" +
                (o.kv.length ? "" : '<span class="muted">empty</span>');
            else body = '<span class="stpv">' + esc(o.text || "") + "</span>";
            return (
              '<div class="stobj" id="obj-' +
              eid.replace(/\W/g, "_") +
              "-" +
              id +
              '"><p class="stobjt">' +
              esc(o.t) +
              "</p>" +
              body +
              "</div>"
            );
          })
          .join("")
      : "";
    p.querySelector(".step-out pre").textContent = st ? t.out.slice(0, st.out) : t.out;
    requestAnimationFrame(function () {
      arrows(eid, p);
    });
  }
  function arrows(eid, p) {
    var mem = p.querySelector(".step-mem"),
      svg = p.querySelector(".step-arrows");
    if (!mem || !svg) return;
    var R = mem.getBoundingClientRect();
    svg.setAttribute("width", R.width);
    svg.setAttribute("height", mem.scrollHeight);
    var html =
      '<defs><marker id="ah-' +
      eid.replace(/\W/g, "_") +
      '" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto"><path d="M0,0 L10,5 L0,10 z" fill="currentColor"/></marker></defs>';
    mem.querySelectorAll(".stptr").forEach(function (d) {
      var o = mem.querySelector("#obj-" + eid.replace(/\W/g, "_") + "-" + d.dataset.ref);
      if (!o) return;
      var a = d.getBoundingClientRect(),
        b = o.getBoundingClientRect();
      var x1 = a.left + a.width / 2 - R.left,
        y1 = a.top + a.height / 2 - R.top,
        x2 = b.left - R.left - 2,
        y2 = b.top + 14 - R.top;
      if (x2 < x1) x2 = b.left + b.width / 2 - R.left;
      var mx = (x1 + x2) / 2;
      html +=
        '<path d="M' +
        x1 +
        "," +
        y1 +
        " C" +
        mx +
        "," +
        y1 +
        " " +
        mx +
        "," +
        y2 +
        " " +
        x2 +
        "," +
        y2 +
        '" fill="none" stroke="currentColor" stroke-width="1.5" marker-end="url(#ah-' +
        eid.replace(/\W/g, "_") +
        ')"/>';
    });
    svg.innerHTML = html;
  }
  document.addEventListener(
    "click",
    function (e) {
      var b = e.target.closest && e.target.closest('[data-act^="step"]');
      if (!b) return;
      var p = b.closest(".step"),
        eid = b.dataset.id || (p && p.dataset.id);
      if (b.dataset.act === "stepgo") {
        e.preventDefault();
        stepGo(eid);
      } else if (b.dataset.act === "stepx")
        stepMove(eid, b.dataset.d === "first" || b.dataset.d === "last" ? b.dataset.d : +b.dataset.d);
      else if (b.dataset.act === "stepclose" && p) {
        p.remove();
        delete ST[eid];
      }
    },
    true,
  );

  /* ------------------------------------------------------------------ Listen */
  var TTS = null,
    LS = null;
  try {
    if (window.claude && claude.use)
      claude.use("tts").then(
        function (t) {
          TTS = t || null;
        },
        function () {},
      );
  } catch (e) {}
  // The natural voice (Piper, run in a web worker; see voice-worker.js and VoicePack in courseapp.py).
  // Only the offline app has it: its server downloads the voice on request and serves the files.
  // VP is the server's answer about it (null: no server, such as the online page or file://).
  var VP = null,
    PIPER = false,
    SILENCE = "data:audio/wav;base64,UklGRiQAAABXQVZFZm10IBAAAAABAAEAQB8AAEAfAAABAAgAZGF0YQAAAAA=";
  function vpRefresh() {
    return fetch("api/voicepack", { cache: "no-store" })
      .then(function (r) {
        return r.ok ? r.json() : null;
      })
      .then(function (st) {
        VP = st;
        PIPER = !!(st && st.installed);
        vpPanel();
        return st;
      })
      .catch(function () {});
  }
  if (!(window.claude && claude.use) && /^https?:$/.test(location.protocol)) vpRefresh();

  // The worker loads the voice once, then turns each paragraph into a WAV file on request.
  var VW = null,
    vwReady = null,
    vwNext = 1,
    vwWait = {};
  function voiceWorker() {
    if (vwReady) return vwReady;
    vwReady = new Promise(function (resolve, reject) {
      VW = new Worker("voice-worker.js");
      VW.onmessage = function (e) {
        var m = e.data;
        if (m.type === "ready") return resolve();
        var w = m.id != null ? vwWait[m.id] : null;
        if (m.type === "error" && !w) {
          vwReady = null; // let a later Listen try again
          return reject(new Error(m.message));
        }
        if (!w) return;
        delete vwWait[m.id];
        if (m.type === "audio") w.resolve(new Blob([m.wav], { type: "audio/wav" }));
        else w.reject(new Error(m.message));
      };
      VW.postMessage({ type: "init", voice: VP.voice });
    });
    return vwReady;
  }
  // Audio for paragraph k; kept so the next paragraph is ready by the time the current one ends.
  function piperAudio(k) {
    if (!LS) return Promise.reject();
    if (!LS.audio[k]) {
      var text = LS.texts[k];
      LS.audio[k] = voiceWorker().then(function () {
        return new Promise(function (resolve, reject) {
          var id = vwNext++;
          vwWait[id] = { resolve: resolve, reject: reject };
          VW.postMessage({ type: "speak", id: id, text: text });
        });
      });
    }
    return LS.audio[k];
  }

  // The "Natural voice" panel in the Options view: get it, watch the download, or remove it.
  function vpPanel() {
    var host = document.getElementById("vpanel");
    if (!host && VP && typeof currentView === "function" && currentView() === "options") {
      var anchor = document.getElementById("resetp");
      if (!anchor) return;
      anchor.insertAdjacentHTML(
        "beforebegin",
        '<section class="panel" id="vpanel" style="margin-top:20px"></section>',
      );
      host = document.getElementById("vpanel");
    }
    if (!host || !VP) return;
    var mb = function (n) {
      return Math.round(n / 1048576);
    };
    var body;
    if (VP.downloading) {
      var done = (VP.progress && VP.progress.done) || 0;
      body =
        '<p class="note">Downloading the natural voice: ' +
        mb(done) +
        " of about " +
        mb(VP.size) +
        ' MB.</p><progress max="' +
        VP.size +
        '" value="' +
        done +
        '" style="width:100%"></progress>';
    } else if (VP.installed) {
      body =
        '<p class="note">On. <strong>Listen</strong> reads with a natural voice (' +
        esc(VP.voice) +
        "), entirely on this computer.</p>" +
        '<div class="row"><button class="btn small" data-act="vpremove">Remove the natural voice</button></div>';
    } else {
      body =
        '<p class="note">Your browser\'s own voices can sound robotic. Get a natural voice for <strong>Listen</strong>: one download of about ' +
        mb(VP.size) +
        " MB, kept on this computer for both courses. Each file is checked against its fingerprint before it is used.</p>" +
        (VP.error
          ? '<p class="note" style="color:var(--warn)">The last download failed: ' + esc(VP.error) + "</p>"
          : "") +
        '<div class="row"><button class="btn primary small" data-act="vpget">Get the natural voice</button></div>';
    }
    host.innerHTML = "<h2>Natural voice</h2>" + body;
  }
  function vpAction(action) {
    return fetch("api/voicepack", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ action: action }),
    })
      .then(function (r) {
        return r.json();
      })
      .then(function (st) {
        VP = Object.assign(VP || {}, st);
        PIPER = !!st.installed;
        vpPanel();
        if (st.downloading) vpWatch();
      })
      .catch(function () {
        toast("The course server didn't answer.");
      });
  }
  function vpWatch() {
    setTimeout(function () {
      vpRefresh().then(function (st) {
        if (st && st.downloading) vpWatch();
        else if (st && st.installed) toast("The natural voice is ready. Press Listen on any lesson.");
      });
    }, 1000);
  }
  document.addEventListener("click", function (e) {
    var b = e.target.closest && e.target.closest('[data-act="vpget"],[data-act="vpremove"]');
    if (b) vpAction(b.dataset.act === "vpget" ? "download" : "remove");
  });

  function piperPlay(k) {
    if (!LS || k >= LS.texts.length) return lsStop();
    lsMark(k);
    if (LS.player) LS.player.pause(); // Skip: stop the current paragraph straight away
    var gen = (LS.call = (LS.call || 0) + 1);
    piperAudio(k).then(
      function (blob) {
        if (!LS || LS.call !== gen) return;
        // Reuse the element unlocked by the Listen click (see lsStart): the audio arrives a moment
        // after the click, and browsers may refuse to start sound on a new element by then.
        var a = LS.player;
        if (a.src.indexOf("blob:") === 0) URL.revokeObjectURL(a.src);
        a.src = URL.createObjectURL(blob);
        a.defaultPlaybackRate = a.playbackRate = LS.rate; // keeps the pitch, only the pace changes
        a.onended = function () {
          if (LS && LS.call === gen) piperPlay(k + 1);
        };
        a.play().catch(function (err) {
          if (LS && LS.call === gen)
            lsNotice(
              "The browser didn't play the sound (" +
                ((err && err.name) || "blocked") +
                "). Press Listen again, or allow sound for this page in the address bar.",
            );
        });
        if (k + 1 < LS.texts.length) piperAudio(k + 1).catch(function () {}); // fetch the next one now
      },
      function (err) {
        if (!LS || LS.call !== gen) return;
        // Piper failed: carry on with the browser's voices rather than going silent.
        LS.eng = "web";
        lsSpeakFrom(k);
        lsNotice(
          "The natural voice failed (" +
            ((err && err.message) || "error") +
            "); using your browser's voices.",
        );
        lsCheckVoices();
      },
    );
  }
  function decorateListen(root) {
    (root || document).querySelectorAll("details.item .ibody").forEach(function (body) {
      var row = body.querySelector(":scope > .row");
      if (!row || row.querySelector(".ls-btn")) return;
      var b = document.createElement("button");
      b.type = "button";
      b.className = "linkbtn ls-btn";
      b.dataset.act = "lsgo";
      b.innerHTML = '<span aria-hidden="true">🔊</span> Listen';
      b.title = "Read this lesson aloud";
      row.appendChild(b);
    });
  }
  function lsParts(body) {
    var sel =
      ":scope > p.muted, section.deep:not(.traps) > p, section.deep ul.how > li, section.eg > p.egt, section.eg > p.note:not(.try-locked), section.traps li, section.keys li";
    return Array.prototype.filter.call(body.querySelectorAll(sel), function (x) {
      return x.offsetParent !== null && x.innerText.trim();
    });
  }
  function lsBar() {
    var b = document.getElementById("lsbar");
    if (b) return b;
    b = el(
      '<div id="lsbar" role="region" aria-label="Listening"><span class="lsn"></span>' +
        '<button type="button" class="btn small" data-act="lspause">Pause</button>' +
        '<button type="button" class="btn small" data-act="lsskip">Skip ▶</button>' +
        '<button type="button" class="btn small" data-act="lsrate">1×</button>' +
        '<button type="button" class="btn small" data-act="lsstop">Stop</button>' +
        '<span class="lsw" role="status" hidden></span></div>',
    );
    document.body.appendChild(b);
    return b;
  }
  // Show a message in the listening bar, where it stays until the bar closes (a toast vanishes
  // too fast to read an install instruction).
  function lsNotice(msg) {
    var w = document.querySelector("#lsbar .lsw");
    if (!w) return toast(msg);
    w.textContent = msg;
    w.hidden = false;
  }
  function lsMark(i) {
    if (!LS) return;
    LS.parts.forEach(function (x, k) {
      x.classList.toggle("ls-reading", k === i);
    });
    if (LS.parts[i]) LS.parts[i].scrollIntoView({ block: "center", behavior: "smooth" });
    LS.i = i;
    var n = document.querySelector("#lsbar .lsn");
    if (n) n.textContent = "Reading " + (i + 1) + " of " + LS.parts.length;
  }
  function lsStop() {
    if (!LS) return;
    try {
      if (LS.eng === "tts") TTS.stop();
      else if (LS.eng === "piper") {
        LS.call = -1;
        if (LS.player) LS.player.pause();
      } else speechSynthesis.cancel();
    } catch (e) {}
    LS.parts.forEach(function (x) {
      x.classList.remove("ls-reading");
    });
    LS = null;
    var b = document.getElementById("lsbar");
    if (b) b.remove();
  }
  function lsSpeakFrom(i) {
    if (!LS) return;
    if (i >= LS.parts.length) return lsStop();
    lsMark(i);
    var texts = LS.parts.map(function (x) {
      return x.innerText.replace(/\s+/g, " ").trim().slice(0, 1900);
    });
    if (LS.eng === "piper") {
      LS.texts = texts;
      return piperPlay(i);
    }
    if (LS.eng === "tts") {
      TTS.stop();
      var lines = texts.slice(i).map(function (t, k) {
        return { text: t, id: String(i + k) };
      });
      var call = (LS.call = (LS.call || 0) + 1); // a newer speak() replaces this one
      TTS.speak(lines, { rate: LS.rate }).then(
        function () {
          if (LS && LS.call === call && LS.i >= LS.parts.length - 1) lsStop();
        },
        function (err) {
          if (!LS || LS.call !== call) return; // stopped, skipped or replaced: not a failure
          var code = (err && err.code) || "";
          if (code === "viewer_stopped") return lsStop();
          if (code === "busy") return lsNotice("Stop dictating first, then press Listen again.");
          // Claude's voice isn't available (turned off, rate limited, unavailable): use the browser's.
          if (window.speechSynthesis && typeof SpeechSynthesisUtterance !== "undefined") {
            LS.eng = "web";
            lsSpeakFrom(LS.i);
            lsNotice(
              "Claude's voice isn't available here (" + (code || "error") + "); using your browser's voices.",
            );
            lsCheckVoices();
          } else lsNotice("Reading aloud isn't available here (" + (code || "error") + ").");
        },
      );
    } else {
      speechSynthesis.cancel();
      var go = function (k) {
        if (!LS || k >= texts.length) return lsStop();
        lsMark(k);
        var u = new SpeechSynthesisUtterance(texts[k]);
        u.rate = LS.rate;
        var v = lsVoice();
        if (v) u.voice = v;
        u.onend = function () {
          if (LS && LS.i === k && !LS.skipping) go(k + 1);
        };
        LS.skipping = false;
        speechSynthesis.speak(u);
      };
      go(i);
    }
  }
  function lsVoice() {
    try {
      var vs = speechSynthesis.getVoices(),
        lang = (document.documentElement.lang || "en").slice(0, 2);
      return (
        vs.filter(function (v) {
          return v.lang && v.lang.slice(0, 2) === lang;
        })[0] || null
      );
    } catch (e) {
      return null;
    }
  }
  // The browser's own voices come from the system. Some browsers list them a moment late, so check
  // again after a pause; if there are still none, nothing will be heard, so say how to get some.
  function lsCheckVoices() {
    if (speechSynthesis.getVoices().length) return;
    setTimeout(function () {
      if (!LS || LS.eng !== "web" || speechSynthesis.getVoices().length) return;
      speechSynthesis.cancel();
      if (VP && !VP.installed)
        return lsNotice(
          'No speech voices found in this browser. Get the natural voice instead: in the Options view, press "Get the natural voice" (one download, kept on this computer).',
        );
      lsNotice(
        /Linux/.test(navigator.userAgent)
          ? "No speech voices found. Install speech-dispatcher and espeak-ng (Arch/CachyOS: sudo pacman -S speech-dispatcher espeak-ng), then restart the browser."
          : "No speech voices found. Add a voice in your system's speech or accessibility settings, then restart the browser.",
      );
    }, 1500);
  }
  function lsStart(body) {
    lsStop();
    var parts = lsParts(body);
    if (!parts.length) return toast("Nothing to read in this lesson.");
    var eng = TTS
      ? "tts"
      : PIPER
        ? "piper"
        : window.speechSynthesis && typeof SpeechSynthesisUtterance !== "undefined"
          ? "web"
          : "";
    if (!eng) return toast("This browser can't read aloud.");
    LS = { parts: parts, i: 0, eng: eng, rate: 1, audio: {} };
    if (eng === "piper") {
      // Start a silent sound now, while the click still counts as permission to play; the same
      // element then plays Piper's audio when it arrives.
      LS.player = new Audio(SILENCE);
      LS.player.play().catch(function () {});
    }
    lsBar();
    if (eng === "web") lsCheckVoices();
    if (eng === "tts")
      TTS.onLine(function (o) {
        if (LS && o && o.id != null) lsMark(+o.id);
      });
    lsSpeakFrom(0);
  }
  document.addEventListener(
    "click",
    function (e) {
      var b = e.target.closest && e.target.closest('[data-act^="ls"]');
      if (!b) return;
      var a = b.dataset.act;
      if (a === "lsgo") {
        e.preventDefault();
        lsStart(b.closest(".ibody"));
      } else if (!LS) return;
      else if (a === "lsstop") lsStop();
      else if (a === "lsskip") {
        LS.skipping = true;
        lsSpeakFrom(LS.i + 1);
      } else if (a === "lspause") {
        var paused = b.textContent === "Resume";
        try {
          if (LS.eng === "tts") {
            if (paused) TTS.resume();
            else TTS.pause();
          } else if (LS.eng === "piper") {
            if (LS.player) paused ? LS.player.play() : LS.player.pause();
          } else {
            if (paused) speechSynthesis.resume();
            else speechSynthesis.pause();
          }
        } catch (x) {}
        b.textContent = paused ? "Pause" : "Resume";
      } else if (a === "lsrate") {
        var r = { 1: 1.2, 1.2: 0.85, 0.85: 1 }[String(LS.rate)] || 1;
        LS.rate = r;
        b.textContent = r + "×";
        if (LS.eng === "tts") {
          try {
            TTS.setRate(r);
          } catch (x) {}
        } else if (LS.eng === "piper") {
          if (LS.player) LS.player.playbackRate = r;
        } else {
          LS.skipping = true;
          lsSpeakFrom(LS.i);
        }
      }
    },
    true,
  );

  /* ------------------------------------------------------------------ Interview mode */
  var IV = null,
    IV_MIN = 45;
  function ivGradable() {
    return PY || (typeof canGrade !== "undefined" ? !!canGrade : true);
  }
  function ivPool() {
    var out = [];
    TRACK1_MODULES.forEach(function (m) {
      if (m.track === "P") return;
      if (
        !m.items.every(function (i) {
          return PROGRESS.done && PROGRESS.done[i.id];
        })
      )
        return;
      m.items.forEach(function (it) {
        it.ex.forEach(function (x) {
          var g = GRADE[x.id];
          if (g && g.cases && g.cases.length && !g.partial && !g.mutation && !/^Refactor/.test(x.t))
            out.push({ it: it, e: x, m: m });
        });
      });
    });
    return out;
  }
  function ivCard() {
    var pool = ivPool();
    var body = !ivGradable()
      ? '<p class="muted">Interview practice grades your code, which the Rust course does when it runs on your computer (python3 start.py).</p>'
      : pool.length < 3
        ? '<p class="muted">Finish a whole chapter to unlock it: problems come only from chapters you\'ve completed.</p>'
        : '<div class="row"><button type="button" class="btn primary" data-act="ivstart">Start a ' +
          IV_MIN +
          "-minute interview</button></div>";
    var hist = (PROGRESS.ivlog || [])
      .slice(-3)
      .reverse()
      .map(function (h) {
        return (
          "<li>" +
          esc(fmtDateLong ? fmtDateLong(h.d) : h.d) +
          ": " +
          h.p +
          " of " +
          h.n +
          " solved in " +
          h.m +
          " min</li>"
        );
      })
      .join("");
    return (
      '<section class="panel iv-card"><p class="eyebrow">Interview practice</p><h2>Three problems, ' +
      IV_MIN +
      " minutes, no hints</h2>" +
      '<p class="muted">Problems come from chapters you\'ve finished. Hints, solutions and notes are hidden until you finish; your saved code comes back afterwards.</p>' +
      body +
      (hist ? '<ul class="iv-hist">' + hist + "</ul>" : "") +
      "</section>"
    );
  }
  var _render = render;
  render = function () {
    var r = _render.apply(this, arguments);
    try {
      vpPanel();
    } catch (e) {}
    try {
      if (typeof currentView === "function" && currentView() === "review" && !IV) {
        var host = document.querySelector(".rv") || document.querySelector("main");
        if (host && !host.querySelector(".iv-card")) host.insertAdjacentHTML("afterbegin", ivCard());
      }
    } catch (e) {}
    return r;
  };
  function shuffle(a) {
    for (var i = a.length - 1; i > 0; i--) {
      var j = Math.floor(Math.random() * (i + 1)),
        t = a[i];
      a[i] = a[j];
      a[j] = t;
    }
    return a;
  }
  function ivStart() {
    var pool = ivPool();
    if (pool.length < 3) return;
    var fresh = pool.filter(function (p) {
      return !PROGRESS.ex[p.e.id] || diffDays(PROGRESS.ex[p.e.id], today()) > 30;
    });
    var pick = shuffle(fresh.length >= 3 ? fresh : pool).slice(0, 3);
    IV = {
      list: pick,
      i: 0,
      start: Date.now(),
      end: Date.now() + IV_MIN * 60000,
      prev: {},
      had: {},
      solved: {},
    };
    pick.forEach(function (p) {
      IV.prev[p.e.id] = CODE[p.e.id] != null ? CODE[p.e.id] : null;
      IV.had[p.e.id] = !!PROGRESS.ex[p.e.id];
    });
    document.documentElement.classList.add("interviewing");
    ivBar();
    ivOpen(0);
    IV.tick = setInterval(ivTick, 1000);
  }
  function ivBar() {
    var b = document.getElementById("ivbar");
    if (!b) {
      b = el('<div id="ivbar" role="region" aria-label="Interview"></div>');
      document.body.appendChild(b);
    }
    var p = IV.list[IV.i];
    b.innerHTML =
      "<b>Interview</b><span>Problem " +
      (IV.i + 1) +
      " of 3" +
      (IV.solved[p.e.id] ? " ✓" : "") +
      '</span><span class="ivt"></span><span class="grow"></span>' +
      '<button type="button" class="btn small" data-act="ivgo" data-d="-1"' +
      (IV.i ? "" : " disabled") +
      ">◀ Previous</button>" +
      '<button type="button" class="btn small" data-act="ivgo" data-d="1"' +
      (IV.i < 2 ? "" : " disabled") +
      ">Next ▶</button>" +
      '<button type="button" class="btn small primary" data-act="ivend">Finish</button>';
    ivTick();
  }
  function ivTick() {
    if (!IV) return;
    var left = Math.max(0, IV.end - Date.now()),
      m = Math.floor(left / 60000),
      s = Math.floor(left / 1000) % 60;
    var t = document.querySelector("#ivbar .ivt");
    if (t) {
      t.textContent = m + ":" + (s < 10 ? "0" : "") + s + " left";
      t.classList.toggle("low", left < 5 * 60000);
    }
    if (!left) ivEnd(true);
  }
  function ivOpen(i) {
    IV.i = i;
    var p = IV.list[i],
      eid = p.e.id;
    openItem(p.it.id);
    setTimeout(function () {
      if (!IV.touched) IV.touched = {};
      if (!IV.touched[eid]) {
        IV.touched[eid] = 1;
        setCode(eid, (GRADE[eid] && GRADE[eid].starter) || "");
      }
      var x = document.querySelector('input[data-act="ex"][data-id="' + eid + '"]');
      document.querySelectorAll(".iv-lesson").forEach(function (z) {
        z.classList.remove("iv-lesson");
      });
      document.querySelectorAll(".iv-on").forEach(function (z) {
        z.classList.remove("iv-on");
      });
      if (x) {
        for (var y = x.parentElement; y; y = y.parentElement)
          if (y.tagName === "DETAILS" && !y.open) y.open = true;
        var li = x.closest("li"),
          body = x.closest(".ibody");
        if (li) li.classList.add("iv-on");
        if (body) body.classList.add("iv-lesson");
        var top = (li || x).getBoundingClientRect().top + window.scrollY - 80;
        window.scrollTo({ top: Math.max(0, top), behavior: "smooth" });
      }
      ivBar();
    }, 300);
  }
  function ivEnd(timeUp) {
    if (!IV) return;
    clearInterval(IV.tick);
    var mins = Math.round((Date.now() - IV.start) / 60000),
      n = 0;
    var rows = IV.list
      .map(function (p) {
        var eid = p.e.id,
          ok = !!IV.solved[eid];
        if (ok) n++;
        if (!(ok && !IV.had[eid]))
          setCode(eid, IV.prev[eid] != null ? IV.prev[eid] : (GRADE[eid] && GRADE[eid].starter) || "");
        return (
          '<li class="' +
          (ok ? "ok" : "bad") +
          '"><span class="mk">' +
          (ok ? "✓" : "✗") +
          "</span>" +
          esc(p.e.t) +
          " <small>(" +
          esc(p.it.id) +
          (ok ? ", solved at " + IV.solved[eid] + " min" : "") +
          ")</small> " +
          '<button type="button" class="linkbtn" data-act="ivopen" data-id="' +
          esc(p.it.id) +
          '" data-ex="' +
          esc(eid) +
          '">Open</button></li>'
        );
      })
      .join("");
    PROGRESS.ivlog = (PROGRESS.ivlog || []).concat([{ d: today(), n: 3, p: n, m: mins }]).slice(-20);
    save();
    IV = null;
    document.documentElement.classList.remove("interviewing");
    document.querySelectorAll(".iv-lesson,.iv-on").forEach(function (z) {
      z.classList.remove("iv-lesson", "iv-on");
    });
    var b = document.getElementById("ivbar");
    if (b) b.remove();
    var d = el(
      '<div class="iv-sum" role="dialog" aria-modal="true" aria-label="Interview summary"><div class="iv-box"><h2>' +
        (timeUp ? "Time's up" : "Interview finished") +
        "</h2>" +
        "<p>" +
        n +
        " of 3 solved in " +
        (mins < 1 ? "under a minute" : mins + " minute" + (mins === 1 ? "" : "s")) +
        '.</p><ul class="wt-list">' +
        rows +
        "</ul>" +
        '<p class="muted">Your earlier code for these exercises is back (a problem you solved for the first time keeps your interview answer). Hints and solutions are visible again.</p>' +
        '<div class="row"><button type="button" class="btn primary" data-act="ivclose">Done</button></div></div></div>',
    );
    document.body.appendChild(d);
    d.querySelector('[data-act="ivclose"]').focus();
  }
  if (typeof doRun === "function") {
    var _ivRun = doRun;
    doRun = function (eid, mode) {
      var p = _ivRun.apply(this, arguments);
      if (IV && mode === "check")
        Promise.resolve(p).then(function () {
          var a = PROGRESS.auto && PROGRESS.auto[eid];
          if (
            IV &&
            a &&
            a.t &&
            a.p === a.t &&
            IV.list.some(function (x) {
              return x.e.id === eid;
            }) &&
            !IV.solved[eid]
          ) {
            IV.solved[eid] = Math.max(1, Math.round((Date.now() - IV.start) / 60000));
            ivBar();
            if (
              IV.list.every(function (x) {
                return IV.solved[x.e.id];
              })
            )
              setTimeout(function () {
                ivEnd(false);
              }, 1200);
          }
        });
      return p;
    };
  }
  document.addEventListener(
    "click",
    function (e) {
      var b = e.target.closest && e.target.closest('[data-act^="iv"]');
      if (!b) return;
      var a = b.dataset.act;
      e.preventDefault();
      if (a === "ivstart") ivStart();
      else if (a === "ivgo" && IV) ivOpen(Math.max(0, Math.min(2, IV.i + +b.dataset.d)));
      else if (a === "ivend") ivEnd(false);
      else if (a === "ivclose") {
        var d = b.closest(".iv-sum");
        if (d) d.remove();
        render();
      } else if (a === "ivopen") {
        var d2 = b.closest(".iv-sum");
        if (d2) d2.remove();
        openItem(b.dataset.id);
      }
    },
    true,
  );

  /* ------------------------------------------------------------------ wiring */
  var _hl = highlight;
  highlight = function (root) {
    _hl.apply(this, arguments);
    try {
      decorateWT(root);
      decorateStep(root);
      decorateListen(root);
    } catch (e) {}
  };
})();
