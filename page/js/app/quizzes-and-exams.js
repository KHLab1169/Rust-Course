/* Quizzes, exams and courses: module quizzes, the courses year by year, exam and
   certification-practice papers, scoring, letter grades and the average. Part of the app's shared
   scope: course.json sets the order. */
/* ================= quizzes, exams, courses ================= */
var QUIZ = (window.PYCC_CONTENT || {}).quiz || {},
  CERT = (window.PYCC_CONTENT || {}).cert || {};
/* QUIZMIX:BEGIN */
(function () {
  function mix(q) {
    if (!q || !Array.isArray(q.options) || !Array.isArray(q.answer) || q.options.length < 2 || q._mixed)
      return;
    var key = String(q.id || q.prompt || ""),
      h = 2166136261;
    for (var i = 0; i < key.length; i++) {
      h ^= key.charCodeAt(i);
      h = Math.imul(h, 16777619) >>> 0;
    }
    var order = q.options.map(function (_, i) {
      return i;
    });
    for (var k = order.length - 1; k > 0; k--) {
      h = (Math.imul(h, 1103515245) + 12345) >>> 0;
      var j = (h >>> 8) % (k + 1),
        t = order[k];
      order[k] = order[j];
      order[j] = t;
    }
    q.options = order.map(function (i) {
      return q.options[i];
    });
    q.answer = q.answer
      .map(function (a) {
        return order.indexOf(a);
      })
      .sort(function (a, b) {
        return a - b;
      });
    q._mixed = 1;
  }
  Object.keys(QUIZ).forEach(function (m) {
    (QUIZ[m] || []).forEach(mix);
  });
  Object.keys(CERT).forEach(function (c) {
    ((CERT[c] || {}).questions || []).forEach(mix);
  });
})();
/* QUIZMIX:END */
var COURSES = [
  { code: "RS101", t: "Rust Fundamentals", y: 1, mods: ["c1", "c3", "c4", "c5", "c6"] },
  { code: "RS102", t: "Modules, Collections, Errors and Generics", y: 1, mods: ["c7", "c8", "c9", "c10"] },
  {
    code: "RS103",
    t: "Testing, Functional Rust, Cargo and Smart Pointers",
    y: 1,
    mods: ["c11", "c13", "c14", "c15"],
  },
  { code: "RS104", t: "Concurrency, Async and Trait Objects", y: 1, mods: ["c16", "c17", "c18"] },
  { code: "RS105", t: "Patterns and Advanced Rust", y: 1, mods: ["c19", "c20"] },
  { code: "RS150", t: "Book Projects Studio", y: 1, mods: ["c2", "c12", "c21"], studio: true },
  { code: "RS201", t: "The Language in Depth", y: 2, mods: ["a1", "a2", "a3"] },
  { code: "RS202", t: "Errors, Abstractions and Tooling", y: 2, mods: ["a4", "a5", "a6"] },
  { code: "RS203", t: "Concurrency, Async and Metaprogramming", y: 2, mods: ["a7", "a8", "a9"] },
  { code: "RS204", t: "Quality Engineering and the Ecosystem", y: 2, mods: ["a10", "a11", "a12"] },
  { code: "RS205", t: "The Wider Ecosystem: Roadmap Extras", y: 2, mods: ["a14"] },
  { code: "RS206", t: "Software Engineering Practice", y: 2, mods: ["a15"] },
  { code: "RS295", t: "Career Toolkit: Rust in QA, CI and Python", y: 2, mods: ["a13"] },
  { code: "RS301", t: "QA and Security Tools Studio", y: 3, mods: ["q1", "q2", "q3"], studio: true },
  { code: "RS302", t: "Web and Systems Studio", y: 3, mods: ["w1", "w2", "w3"], studio: true },
];
COURSES.forEach(function (c) {
  c.credits = 3;
});
var YEARS = { 1: "Year 1 · Foundations", 2: "Year 2 · Advanced", 3: "Year 3 · Portfolio" };
function modById(id) {
  return TRACK1_MODULES.find(function (m) {
    return m.id === id;
  });
}
function courseOf(modId) {
  return COURSES.find(function (c) {
    return c.mods.indexOf(modId) >= 0;
  });
}
function courseItems(c) {
  return ITEMS.filter(function (i) {
    return c.mods.indexOf(i.mod.id) >= 0;
  });
}
function shuffle(a, seed) {
  var r = seed || (Math.random() * 1e9) | 0;
  a = a.slice();
  for (var i = a.length - 1; i > 0; i--) {
    r = (r * 1103515245 + 12345) & 0x7fffffff;
    var j = r % (i + 1);
    var t = a[i];
    a[i] = a[j];
    a[j] = t;
  }
  return a;
}
function poolFor(mods, pool) {
  var out = [];
  mods.forEach(function (m) {
    (QUIZ[m] || []).forEach(function (q) {
      if (q.pool === pool) out.push(q);
    });
  });
  return out;
}
function examDef(c, which) {
  var mods = which === "mid" ? c.mods.slice(0, Math.ceil(c.mods.length / 2)) : c.mods;
  var pool = poolFor(mods, "exam");
  var n = which === "mid" ? Math.min(12, pool.length) : Math.min(24, pool.length);
  return {
    key: c.code + "-" + which,
    title: c.code + " " + (which === "mid" ? "Midterm" : "Final exam"),
    pool: pool,
    n: n,
    minutes: Math.max(10, Math.round(n * 1.6)),
    pass: 60,
    covers: mods
      .map(function (m) {
        var x = modById(m);
        return x ? x.n + " " + x.t : m;
      })
      .join(", "),
  };
}
function certDef(k, set) {
  var c = CERT[k];
  if (!c) return null;
  var qs = [];
  (c.sections || []).forEach(function (sec) {
    var inSec = c.questions.filter(function (q) {
      return q.section === sec.id;
    });
    var half = Math.ceil(inSec.length / 2);
    var part = set === 2 ? inSec.slice(half) : inSec.slice(0, half);
    qs = qs.concat(part.slice(0, sec.items));
  });
  return {
    key: k + "-" + set,
    title: c.exam + " practice exam " + (set === 2 ? "B" : "A"),
    pool: qs,
    n: qs.length,
    minutes: c.minutes,
    pass: c.pass,
    cert: k,
    fixed: true,
  };
}
function exScore(e) {
  var g = PROGRESS.auto && PROGRESS.auto[e.id],
    ta = PROGRESS.ta && PROGRESS.ta[e.id],
    s = 0;
  if (PROGRESS.ex[e.id]) s = PROGRESS.peek[e.id] ? 70 : 100;
  if (g && g.t) s = Math.max(s, g.p === g.t ? 100 : Math.round((g.p / g.t) * 80));
  if (ta && ta.score != null) s = Math.max(s, ta.score);
  return s;
}
function letter(p) {
  return p >= 93
    ? ["A", 4.0]
    : p >= 90
      ? ["A-", 3.7]
      : p >= 87
        ? ["B+", 3.3]
        : p >= 83
          ? ["B", 3.0]
          : p >= 80
            ? ["B-", 2.7]
            : p >= 77
              ? ["C+", 2.3]
              : p >= 73
                ? ["C", 2.0]
                : p >= 70
                  ? ["C-", 1.7]
                  : p >= 60
                    ? ["D", 1.0]
                    : ["F", 0];
}
function courseGrade(c) {
  var its = courseItems(c),
    exs = [];
  its.forEach(function (i) {
    exs = exs.concat(i.ex);
  });
  var exAvg = exs.length
    ? exs.reduce(function (a, e) {
        return a + exScore(e);
      }, 0) / exs.length
    : 0;
  var exDoneL = exs.filter(function (e) {
    return exScore(e) > 0;
  });
  var exSo = exDoneL.length
    ? exDoneL.reduce(function (a, e) {
        return a + exScore(e);
      }, 0) / exDoneL.length
    : 0;
  var touched =
    exs.some(function (e) {
      return exScore(e) > 0;
    }) ||
    its.some(function (i) {
      return PROGRESS.done[i.id];
    });
  var comps;
  if (c.studio) {
    var comp = its.length
      ? (its.filter(function (i) {
          return PROGRESS.done[i.id];
        }).length /
          its.length) *
        100
      : 0;
    comps = [
      { k: "Project work", w: 70, v: exAvg, vs: exSo, has: touched, note: exDoneL.length + "/" + exs.length },
      { k: "Completion", w: 30, v: comp, vs: comp, has: touched },
    ];
  } else {
    var qm = c.mods.filter(function (m) {
      return QUIZ[m] && QUIZ[m].length;
    });
    var qTaken = qm.filter(function (m) {
      return PROGRESS.quiz && PROGRESS.quiz[m];
    });
    var qAvg = qm.length
      ? qm.reduce(function (a, m) {
          return a + (PROGRESS.quiz && PROGRESS.quiz[m] ? PROGRESS.quiz[m].best : 0);
        }, 0) / qm.length
      : 0;
    var mid = PROGRESS.exam && PROGRESS.exam[c.code + "-mid"],
      fin = PROGRESS.exam && PROGRESS.exam[c.code + "-final"];
    var qSo = qTaken.length
      ? qTaken.reduce(function (a, m) {
          return a + PROGRESS.quiz[m].best;
        }, 0) / qTaken.length
      : 0;
    comps = [
      { k: "Exercises", w: 30, v: exAvg, vs: exSo, has: touched, note: exDoneL.length + "/" + exs.length },
      {
        k: "Quizzes",
        w: 20,
        v: qAvg,
        vs: qSo,
        has: qTaken.length > 0,
        note: qTaken.length + "/" + qm.length,
      },
      { k: "Midterm", w: 20, v: mid ? mid.best : 0, vs: mid ? mid.best : 0, has: !!mid, exam: "mid" },
      { k: "Final", w: 30, v: fin ? fin.best : 0, vs: fin ? fin.best : 0, has: !!fin, exam: "final" },
    ].filter(function (x) {
      // A course without exam questions has no exams: waiting for them, it could never be completed.
      return !x.exam || x.has || examDef(c, x.exam).pool.length;
    });
    var weights = comps.reduce(function (a, x) {
      return a + x.w;
    }, 0);
    comps.forEach(function (x) {
      x.w = Math.round((x.w / weights) * 100);
    });
  }
  var any = comps.some(function (x) {
    return x.has;
  });
  var complete = c.studio
    ? its.every(function (i) {
        return PROGRESS.done[i.id];
      })
    : comps.every(function (x) {
        return x.has;
      }) &&
      its.every(function (i) {
        return PROGRESS.done[i.id];
      });
  var hw = comps
    .filter(function (x) {
      return x.has;
    })
    .reduce(function (a, x) {
      return a + x.w;
    }, 0);
  var cur = hw
    ? comps
        .filter(function (x) {
          return x.has;
        })
        .reduce(function (a, x) {
          return a + x.vs * x.w;
        }, 0) / hw
    : 0;
  var final =
    comps.reduce(function (a, x) {
      return a + x.v * x.w;
    }, 0) /
    comps.reduce(function (a, x) {
      return a + x.w;
    }, 0);
  var pct = Math.round(complete ? final : cur);
  return { comps: comps, any: any, complete: complete, pct: pct, letter: letter(pct) };
}
function gpa() {
  var pts = 0,
    cr = 0,
    earned = 0;
  COURSES.forEach(function (c) {
    var g = courseGrade(c);
    if (g.complete) {
      pts += g.letter[1] * c.credits;
      cr += c.credits;
      if (g.pct >= 60) earned += c.credits;
    }
  });
  return { gpa: cr ? pts / cr : null, earned: earned, total: COURSES.length * 3 };
}
var EXAM = null,
  examTick = null;
function startTest(def) {
  if (!def || !def.pool.length) {
    toast("Questions for this test are not available yet.");
    return;
  }
  var seed = Date.now() % 2147483647;
  var qs = def.fixed ? def.pool.slice() : shuffle(def.pool, seed).slice(0, def.n);
  EXAM = { def: def, qs: qs, ans: {}, start: Date.now(), end: Date.now() + def.minutes * 60000, done: false };
  clearInterval(examTick);
  examTick = setInterval(function () {
    if (!EXAM || EXAM.done) {
      clearInterval(examTick);
      return;
    }
    var left = EXAM.end - Date.now(),
      el = document.getElementById("exam-timer");
    if (left <= 0) {
      submitTest(true);
      return;
    }
    if (el) {
      var m = Math.floor(left / 60000),
        s = Math.floor((left % 60000) / 1000);
      el.textContent = m + ":" + twoDigits(s);
      el.classList.toggle("low", left < 120000);
    }
  }, 1000);
  go("grades");
  render();
  window.scrollTo(0, 0);
}
function scoreQs(qs, ans) {
  var right = 0,
    per = [];
  qs.forEach(function (q, i) {
    var a = (ans[i] || []).slice().sort().join(","),
      b = q.answer.slice().sort().join(",");
    var ok = a === b;
    if (ok) right++;
    per.push(ok);
  });
  return {
    right: right,
    total: qs.length,
    pct: qs.length ? Math.round((right / qs.length) * 100) : 0,
    per: per,
  };
}
function submitTest(auto) {
  if (!EXAM || EXAM.done) return;
  clearInterval(examTick);
  var r = scoreQs(EXAM.qs, EXAM.ans);
  EXAM.done = true;
  EXAM.result = r;
  var k = EXAM.def.key;
  PROGRESS.exam = PROGRESS.exam || {};
  var prev = PROGRESS.exam[k];
  var secs = null;
  if (EXAM.def.cert) {
    secs = {};
    EXAM.qs.forEach(function (q, i) {
      var s = secs[q.section] || (secs[q.section] = { r: 0, t: 0 });
      s.t++;
      if (r.per[i]) s.r++;
    });
  }
  PROGRESS.exam[k] = {
    best: Math.max(r.pct, prev ? prev.best : 0),
    last: r.pct,
    n: (prev ? prev.n : 0) + 1,
    at: today(),
    secs: secs || (prev && prev.secs) || null,
  };
  countActivity(1);
  save();
  render();
  window.scrollTo(0, 0);
  toast((auto ? "Time is up. " : "") + "Score: " + r.pct + "%");
}
function qBlock(q, i, state, name) {
  var multi = q.type === "multi",
    sel = state.ans[i] || [],
    done = state.done,
    ok = done && state.result.per[i];
  var opts = q.options
    .map(function (o, j) {
      var on = sel.indexOf(j) >= 0,
        isAns = q.answer.indexOf(j) >= 0;
      var cls = done ? (isAns ? " right" : on ? " wrong" : "") : "";
      return (
        '<label class="qopt' +
        cls +
        '"><input type="' +
        (multi ? "checkbox" : "radio") +
        '" name="' +
        name +
        "-" +
        i +
        '" data-q="' +
        name +
        '" data-i="' +
        i +
        '" data-j="' +
        j +
        '"' +
        (on ? " checked" : "") +
        (done ? " disabled" : "") +
        "><span>" +
        esc(o) +
        "</span></label>"
      );
    })
    .join("");
  return (
    '<li class="q' +
    (done ? (ok ? " ok" : " no") : "") +
    '"><p class="qp"><b>' +
    (i + 1) +
    ".</b> " +
    esc(q.prompt) +
    (multi ? ' <span class="note">(select all that apply)</span>' : "") +
    "</p>" +
    (q.code
      ? '<div class="code"><pre><code class="language-rust">' + esc(q.code) + "</code></pre></div>"
      : "") +
    '<div class="qopts">' +
    opts +
    "</div>" +
    (done && q.explain
      ? '<p class="qx">' + (ok ? "Correct. " : "Not quite. ") + esc(q.explain) + "</p>"
      : "") +
    "</li>"
  );
}
var QSTATE = {};
function quizBlock(m) {
  var qs = (QUIZ[m.id] || []).filter(function (q) {
    return q.pool === "quiz";
  });
  if (!qs.length) return "";
  var st = QSTATE[m.id] || (QSTATE[m.id] = { ans: {}, done: false });
  var rec = PROGRESS.quiz && PROGRESS.quiz[m.id];
  var head =
    '<div class="quiz-h"><h3>' +
    (m.track === "F" ? "Chapter" : "Module") +
    ' quiz</h3><span class="note">' +
    qs.length +
    " questions" +
    (rec ? " · best " + rec.best + "%" : "") +
    " · counts toward " +
    esc((courseOf(m.id) || {}).code || "") +
    "</span></div>";
  if (!st.open && !st.done)
    return (
      '<section class="quiz" data-quiz="' +
      m.id +
      '">' +
      head +
      '<div class="row"><button class="btn primary" data-act="quizopen" data-id="' +
      m.id +
      '">' +
      (rec ? "Retake quiz" : "Start quiz") +
      "</button></div></section>"
    );
  var body =
    '<ol class="qlist">' +
    qs
      .map(function (q, i) {
        return qBlock(q, i, st, "quiz-" + m.id);
      })
      .join("") +
    "</ol>";
  var foot = st.done
    ? '<div class="row"><b>Score: ' +
      st.result.pct +
      "%</b> (" +
      st.result.right +
      " of " +
      st.result.total +
      ')<button class="btn" data-act="quizretake" data-id="' +
      m.id +
      '">Retake</button></div>'
    : '<div class="row"><button class="btn primary" data-act="quizsubmit" data-id="' +
      m.id +
      '">Submit answers</button></div>';
  return '<section class="quiz" data-quiz="' + m.id + '">' + head + body + foot + "</section>";
}
