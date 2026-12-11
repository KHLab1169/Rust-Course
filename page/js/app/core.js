/* Course data lives in JSON blocks the build puts in the page (page/data/*.json). */
function courseData(name) {
  return JSON.parse(document.getElementById("course-" + name).textContent);
}
var CC = window.PYCC_CONTENT || {};
var C = CC.lessons || {},
  RECAP = CC.recaps || {};
var LANG = {
  rust: "rust",
  text: "plaintext",
  markdown: "markdown",
  md: "markdown",
  pycon: "python-repl",
  xml: "xml",
  html: "xml",
  ini: "ini",
  python: "python",
  bash: "bash",
  shell: "bash",
  toml: "ini",
  yaml: "yaml",
  sql: "sql",
  dockerfile: "bash",
  json: "json",
};
function lessonC(id) {
  return C[id] || null;
}
function exC(lid, eid) {
  var l = C[lid];
  return l && l.exercises ? l.exercises[eid] || null : null;
}
function codeBlock(code, lang, key, label) {
  var l = LANG[lang || "rust"] || "plaintext";
  return (
    '<div class="code"><div class="code-h"><span>' +
    esc(NICE_LANG[label || lang || "rust"] || label || lang) +
    '</span><button type="button" data-act="copy" data-key="' +
    esc(key) +
    '">Copy</button></div><pre><code class="language-' +
    l +
    '">' +
    esc(code) +
    "</code></pre></div>"
  );
}
function copyText(key) {
  var p = key.split("|"),
    c;
  if (p[0] === "eg") {
    c = lessonC(p[1]);
    return c && c.example ? c.example.code : "";
  }
  if (p[0] === "cv") {
    var rr = RECAP[p[1]];
    return rr && rr.cv
      ? rr.cv
          .map(function (x) {
            return "- " + x;
          })
          .join("\n")
      : "";
  }
  c = exC(p[1], p[2]);
  return c ? c.solution : "";
}
function highlight(root) {
  if (!window.hljs) return;
  (root || document).querySelectorAll("pre code:not([data-hl])").forEach(function (el) {
    var d = el.closest("details.item");
    if (d && !d.open) return;
    try {
      window.hljs.highlightElement(el);
    } catch (e) {}
    el.setAttribute("data-hl", "1");
  });
}
var shownSol = new Set();

/* ---------- curriculum data ---------- */
var M = courseData("track1");
M.forEach(function (m) {
  m.track = "F";
});
var MA = courseData("track2");
MA.forEach(function (m) {
  m.track = "A";
});
var MPF = courseData("track3");
MPF.forEach(function (m) {
  m.track = "P";
});
M = M.concat(MA, MPF);
M.forEach(function (m) {
  m.items.forEach(function (i) {
    i.mod = m;
  });
});
var ITEMS = [].concat.apply(
  [],
  M.map(function (m) {
    return m.items;
  }),
);
var TOTAL_MIN = ITEMS.reduce(function (a, i) {
  return a + i.min;
}, 0);
/* Difficulty scale, 1 to 5. Module default, with per-lesson overrides. */
var LEVELS = ["", "Novice", "Beginner", "Intermediate", "Advanced", "Expert"];
var LEVEL_DESC = [
  "",
  "No programming knowledge needed",
  "Comfortable with the basics",
  "Builds on several earlier chapters",
  "Professional-level tools and patterns",
  "Large, open-ended work",
];
var LV_MOD = {
  a1: 2,
  a2: 3,
  a3: 4,
  a4: 3,
  a5: 4,
  a6: 3,
  a7: 4,
  a8: 4,
  a9: 4,
  a10: 4,
  a11: 3,
  a12: 4,
  a13: 3,
  a14: 3,
  a15: 4,
  c1: 1,
  c2: 1,
  c3: 1,
  c4: 2,
  c5: 2,
  c6: 2,
  c7: 2,
  c8: 2,
  c9: 2,
  c10: 3,
  c11: 3,
  c12: 3,
  c13: 3,
  c14: 3,
  c15: 4,
  c16: 4,
  c17: 4,
  c18: 4,
  c19: 3,
  c20: 5,
  c21: 4,
  q1: 4,
  q2: 4,
  q3: 4,
  w1: 4,
  w2: 5,
  w3: 4,
};
var LV_ITEM = {
  "A12.1": 4,
  "A12.3": 5,
  "A12.4": 4,
  "Q1.1": 3,
  "Q2.1": 3,
  "Q3.1": 3,
  "W1.1": 3,
  "W2.1": 4,
  "W2.2": 5,
  "W3.1": 3,
};
ITEMS.forEach(function (i) {
  i.lv = LV_ITEM[i.id] || LV_MOD[i.mod.id] || 2;
});
function inTrack(tr) {
  return function (i) {
    return i.mod.track === tr;
  };
}
function pathItems() {
  var p = S.path || "FAP";
  return ITEMS.filter(function (i) {
    return p.indexOf(i.mod.track) >= 0;
  });
}
function pathMin() {
  return pathItems().reduce(function (a, i) {
    return a + i.min;
  }, 0);
}
function nextItem() {
  return pathItems().find(function (i) {
    return !S.done[i.id];
  });
}
function trackName(tr) {
  return tr === "P"
    ? "Track 3 \u00b7 Portfolio"
    : tr === "A"
      ? "Track 2 \u00b7 Advanced"
      : "Track 1 \u00b7 Foundations";
}
function lvDots(lv, withLabel) {
  var d = "";
  for (var k = 1; k <= 5; k++) d += "<i" + (k <= lv ? ' class="on"' : "") + "></i>";
  return (
    '<span class="lv l' +
    lv +
    '" title="Difficulty ' +
    lv +
    " of 5: " +
    LEVELS[lv] +
    '" aria-label="Difficulty ' +
    lv +
    " of 5, " +
    LEVELS[lv] +
    '">' +
    d +
    (withLabel ? "<b>" + LEVELS[lv] + "</b>" : "") +
    "</span>"
  );
}
function lvRange(items) {
  var a = Math.min.apply(
      null,
      items.map(function (i) {
        return i.lv;
      }),
    ),
    b = Math.max.apply(
      null,
      items.map(function (i) {
        return i.lv;
      }),
    );
  return a === b ? "Level " + a : "Levels " + a + "\u2013" + b;
}
var INTERVALS = [1, 3, 7, 14, 30];
var ZEN = [
  "Make illegal states unrepresentable.",
  "Read compiler errors top to bottom; they usually name the fix.",
  "Borrow when you can, clone when it makes the code clearer.",
  "Prefer &str and &[T] parameters.",
  "Return Result for failures you expect; panic for bugs.",
  "Let the types carry the rules.",
  "Small unsafe blocks, each with a SAFETY comment.",
  "cargo clippy is a free code review.",
  "Iterators are as fast as loops and easier to review.",
  "Write the test first, then the code.",
  "Parse, don't validate: turn raw input into checked types once.",
  "Use enums for choices and match for every case.",
  "Keep main thin and put the logic in lib.rs.",
  "Measure performance in release builds.",
  "Lock briefly, and always in the same order.",
  "Threads for computing, async for waiting.",
];

/* ---------- helpers ---------- */
function esc(s) {
  return String(s).replace(/[&<>"']/g, function (c) {
    return { "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c];
  });
}
function pad(n) {
  return String(n).padStart(2, "0");
}
function iso(d) {
  return d.getFullYear() + "-" + pad(d.getMonth() + 1) + "-" + pad(d.getDate());
}
function parse(s) {
  var p = s.split("-").map(Number);
  return new Date(p[0], p[1] - 1, p[2]);
}
function addDays(s, n) {
  var d = parse(s);
  d.setDate(d.getDate() + n);
  return iso(d);
}
function today() {
  return iso(new Date());
}
function diffDays(a, b) {
  return Math.round((parse(a) - parse(b)) / 864e5);
}
function fmtMin(m) {
  var h = Math.floor(m / 60),
    r = Math.round(m % 60);
  if (!h) return r + " min";
  return r ? h + " h " + r + " min" : h + " h";
}
function fmtDate(s) {
  return parse(s).toLocaleDateString(undefined, { weekday: "short", month: "short", day: "numeric" });
}
function fmtFinish(s) {
  var d = parse(s);
  return d.getFullYear() === new Date().getFullYear()
    ? fmtDate(s)
    : d.toLocaleDateString(undefined, { month: "short", day: "numeric", year: "numeric" });
}
function fmtDateLong(s) {
  return parse(s).toLocaleDateString(undefined, {
    weekday: "long",
    month: "long",
    day: "numeric",
    year: "numeric",
  });
}
var DAYN = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];
var DAYS_ORDER = [1, 2, 3, 4, 5, 6, 0];
var DAYS_SHORT = { 0: "Sun", 1: "Mon", 2: "Tue", 3: "Wed", 4: "Thu", 5: "Fri", 6: "Sat" };
var ICS_DAY = { 0: "SU", 1: "MO", 2: "TU", 3: "WE", 4: "TH", 5: "FR", 6: "SA" };

/* ---------- state ---------- */
var KEY = "rscc.v1";
function defaults() {
  return {
    startDate: today(),
    days: [1, 2, 3, 4, 5],
    minutes: 60,
    time: "19:00",
    done: {},
    ex: {},
    notes: {},
    log: {},
    rev: {},
    hint: {},
    peek: {},
    qc: {},
    qcOut: {},
    chk: {},
    alog: [],
    path: "FAP",
    track: "F",
    lvf: 0,
    ts: 0,
  };
}
/* Progress comes back from places the page doesn't control: an imported file, my-progress.json, this
   browser's storage, the account online. cleanState() keeps each known field only if it has the shape
   the page writes, and puts the default in its place otherwise, so a damaged or hostile file can neither
   break the page nor put its own HTML into it. Fields this version doesn't know are kept as they are
   (a newer version may have written them) but nothing here shows them. */
var STATE_DATE = /^\d{4}-\d{2}-\d{2}$/;
function stateNum(min, max) {
  return function (v) {
    return typeof v === "number" && isFinite(v) && v >= min && v <= max ? v : undefined;
  };
}
function stateText(pattern, maxLength) {
  return function (v) {
    return typeof v === "string" && v.length <= maxLength && (!pattern || pattern.test(v)) ? v : undefined;
  };
}
// A record such as {best, last, n, at}: its listed fields must be right, and others are dropped.
function stateRecord(fields, required) {
  return function (v) {
    if (!v || typeof v !== "object" || Array.isArray(v)) return undefined;
    var out = {};
    for (var k in fields) {
      var c = v[k] == null ? undefined : fields[k](v[k]);
      if (c !== undefined) out[k] = c;
      else if (v[k] != null || required.indexOf(k) >= 0) return undefined;
    }
    return out;
  };
}
function stateList(item, maxItems) {
  return function (v) {
    if (!Array.isArray(v)) return undefined;
    var out = [];
    v.slice(-maxItems).forEach(function (x) {
      var c = item(x);
      if (c !== undefined) out.push(c);
    });
    return out;
  };
}
// Ids, dates and "lesson|question" keys: no spaces, quotes or angle brackets.
var STATE_KEY = /^[^\s<>"'&`]{1,120}$/;
function stateMap(value) {
  return function (v) {
    if (!v || typeof v !== "object" || Array.isArray(v)) return undefined;
    var out = {};
    Object.keys(v).forEach(function (k) {
      var c = STATE_KEY.test(k) ? value(v[k]) : undefined;
      if (c !== undefined) out[k] = c;
    });
    return out;
  };
}
var stateDate = stateText(STATE_DATE, 10),
  stateCount = stateNum(0, 1e9),
  statePct = stateNum(0, 100);
var STATE_FIELDS = {
  startDate: stateDate,
  days: stateList(stateNum(0, 6), 7),
  minutes: stateNum(1, 1440),
  time: stateText(/^\d{2}:\d{2}$/, 5),
  done: stateMap(stateDate),
  ex: stateMap(stateDate),
  peek: stateMap(stateDate),
  wt: stateMap(stateDate),
  dbg: stateMap(stateDate),
  notes: stateMap(stateText(null, 100000)),
  wtc: stateMap(stateText(null, 200000)),
  log: stateMap(stateCount),
  hint: stateMap(stateCount),
  skel: stateMap(stateCount),
  qc: stateMap(stateCount),
  qcOut: stateMap(stateCount),
  chk: stateMap(stateList(stateCount, 1000)),
  rev: stateMap(stateRecord({ stage: stateNum(0, 100), due: stateDate }, ["stage", "due"])),
  fc: stateMap(stateRecord({ box: stateNum(0, 100), due: stateDate, last: stateDate }, ["box"])),
  auto: stateMap(stateRecord({ p: stateCount, t: stateCount, at: stateDate }, ["p", "t"])),
  ta: stateMap(stateRecord({ score: statePct, last: statePct, at: stateDate }, ["score"])),
  quiz: stateMap(stateRecord({ best: statePct, last: statePct, n: stateCount, at: stateDate }, ["best"])),
  exam: stateMap(
    stateRecord({ best: statePct, last: statePct, n: stateCount, at: stateDate, secs: stateCount }, ["best"]),
  ),
  // [date, exercise id, tests passed, tests in all, file name]
  alog: stateList(function (a) {
    return Array.isArray(a) &&
      stateDate(a[0]) !== undefined &&
      stateText(STATE_KEY, 120)(a[1]) !== undefined &&
      stateCount(a[2]) !== undefined &&
      stateCount(a[3]) !== undefined &&
      (a[4] == null || stateText(null, 80)(a[4]) !== undefined)
      ? a.slice(0, 5)
      : undefined;
  }, 600),
  ivlog: stateList(stateRecord({ d: stateDate, n: stateCount, p: stateCount, m: stateCount }, ["d"]), 20),
  path: stateText(/^[A-Z]{1,4}$/, 4),
  track: stateText(/^[A-Z]$/, 1),
  mapTrack: stateText(/^[A-Z]$/, 1),
  wgoal: stateNum(1, 30),
  lvf: stateNum(0, 10),
  taOff: stateNum(0, 1),
  ts: stateNum(0, 1e15),
  codeResetAt: stateNum(0, 1e15),
  migA: stateDate,
  migP: stateNum(0, 1),
};
function cleanState(raw) {
  var out = defaults();
  if (!raw || typeof raw !== "object" || Array.isArray(raw)) return out;
  Object.keys(raw).forEach(function (k) {
    if (k === "__proto__" || k === "constructor" || k === "prototype") return;
    if (!(k in STATE_FIELDS)) {
      out[k] = raw[k];
      return;
    }
    var c = raw[k] == null ? undefined : STATE_FIELDS[k](raw[k]);
    if (c !== undefined) out[k] = c;
  });
  return out;
}
// Code drafts: {exercise id: code}.
function cleanCode(raw) {
  return stateMap(stateText(null, 200000))(raw) || {};
}

var S = defaults();
try {
  var raw = localStorage.getItem(KEY);
  if (raw) {
    S = cleanState(JSON.parse(raw));
  } else {
    // New curriculum: start fresh but keep the schedule chosen in the first version
    var old = localStorage.getItem("pycc.v1");
    if (old) {
      var o = JSON.parse(old);
      ["days", "time", "minutes"].forEach(function (k) {
        if (o[k] != null) S[k] = o[k];
      });
    }
  }
  // Bring back progress from the first version (now Track 2, ids prefixed with A)
  if (S.path === "FA" && !S.migP) {
    S.path = "FAP";
  }
  S.migP = 1;
  if (!S.migA) {
    var v1 = localStorage.getItem("pycc.v1");
    if (v1 && migrateV1(JSON.parse(v1))) localStorage.setItem(KEY, JSON.stringify(S));
  }
} catch (e) {}
function migrateV1(o) {
  if (!o || S.migA) return false;
  var any = false;
  ["done", "ex", "notes", "hint", "peek", "rev"].forEach(function (k) {
    Object.keys(o[k] || {}).forEach(function (id) {
      if (!S[k]["A" + id]) {
        S[k]["A" + id] = o[k][id];
        any = true;
      }
    });
  });
  if (any)
    Object.keys(o.log || {}).forEach(function (d) {
      S.log[d] = (S.log[d] || 0) + o.log[d];
    });
  S.migA = today();
  return true;
}
var ref = null,
  DL = null,
  pushing = false,
  again = false,
  saveTimer = null;
// Curriculum items shown open. (Named openItems: a global called open replaced the browser's window.open.)
var openItems = new Set();
var firstNext = nextItem();
if (firstNext) {
  openItems.add(firstNext.id);
  openItems.add(firstNext.mod.id);
  S.track = firstNext.mod.track;
}

function setSync(k) {
  var el = document.getElementById("sync");
  if (!el) return;
  el.setAttribute("data-s", k === "cloud" ? "cloud" : k === "error" ? "error" : "local");
  var t =
    {
      cloud: "Progress saved to your account",
      local: "Saved on this device",
      syncing: "Saving to your account",
      error: "Account unreachable, saved on this device",
    }[k] || "Saved on this device";
  document.getElementById("sync-t").textContent = t;
}
function save() {
  S.ts = Date.now();
  try {
    localStorage.setItem(KEY, JSON.stringify(S));
  } catch (e) {}
  if (typeof DISK !== "undefined" && DISK) diskSoon();
  if (ref) {
    setSync("syncing");
    clearTimeout(saveTimer);
    saveTimer = setTimeout(push, 700);
  }
}
async function push() {
  if (!ref) return;
  if (pushing) {
    again = true;
    return;
  }
  pushing = true;
  try {
    do {
      again = false;
      await ref.set(JSON.parse(JSON.stringify(S)));
    } while (again);
    setSync("cloud");
  } catch (e) {
    setSync("error");
  }
  pushing = false;
}
function bump(n) {
  var t = today();
  S.log[t] = Math.max(0, (S.log[t] || 0) + n);
  if (!S.log[t]) delete S.log[t];
}
function toast(msg) {
  var el = document.getElementById("toast");
  el.textContent = msg;
  el.classList.add("on");
  clearTimeout(toast.t);
  toast.t = setTimeout(function () {
    el.classList.remove("on");
  }, 2600);
}

/* ---------- derived values ---------- */
function exDone(i) {
  return i.ex.filter(function (e) {
    return S.ex[e.id];
  }).length;
}
/* Points, Helsinki-style: every passed test, finished exercise and right quick-check answer counts. */
function itemPoints(i) {
  var got = 0,
    tot = 0;
  i.ex.forEach(function (e) {
    var g = GRADE[e.id];
    if (g && !g.partial && g.cases) {
      var n = g.cases.length,
        a = S.auto && S.auto[e.id];
      tot += n;
      got += S.ex[e.id] ? n : Math.min(n, a ? a.p : 0);
    } else {
      tot += 2;
      got += S.ex[e.id] ? 2 : 0;
    }
  });
  (CHECKS[i.id] || []).forEach(function (q, k) {
    tot += 1;
    if (S.qc[i.id + "|" + k] === q.answer) got += 1;
  });
  var d = DEEP[i.id];
  if (d && d.examples)
    d.examples.forEach(function (x, k) {
      if (x.check) {
        tot += 1;
        if (S.qc[i.id + "|x" + k] === x.check.answer) got += 1;
      }
    });
  return { got: got, tot: tot };
}
function modPoints(m) {
  return m.items.reduce(
    function (a, i) {
      var p = itemPoints(i);
      return { got: a.got + p.got, tot: a.tot + p.tot };
    },
    { got: 0, tot: 0 },
  );
}
function stats() {
  var items = pathItems(),
    tot = pathMin();
  var done = items.filter(function (i) {
    return S.done[i.id];
  });
  var doneMin = done.reduce(function (a, i) {
    return a + i.min;
  }, 0);
  return {
    total: items.length,
    done: done.length,
    doneMin: doneMin,
    totalMin: tot,
    pct: tot ? Math.round((doneMin / tot) * 100) : 0,
  };
}
function calcStreak() {
  var t = today(),
    n = 0;
  for (var i = 0; i < 400; i++) {
    var d = addDays(t, -i);
    if (S.log[d]) {
      n++;
    } else if (!S.days.includes(parse(d).getDay())) {
      continue;
    } else if (d === t) {
      continue;
    } else break;
  }
  return n;
}
function plannedSessions() {
  var n = 0,
    t = today();
  for (var d = S.startDate; d < t && n < 3000; d = addDays(d, 1)) {
    if (S.days.includes(parse(d).getDay())) n++;
  }
  return n;
}
function projection() {
  var st = stats(),
    rem = st.totalMin - st.doneMin;
  if (rem <= 0 || !S.days.length || !S.minutes) return null;
  var sessions = Math.ceil(rem / S.minutes),
    d = S.startDate > today() ? S.startDate : today(),
    n = 0;
  for (var i = 0; i < 6000; i++) {
    if (S.days.includes(parse(d).getDay())) {
      n++;
      if (n >= sessions) return d;
    }
    d = addDays(d, 1);
  }
  return null;
}
function sessionsAhead() {
  if (S.startDate > today()) return 0;
  return (stats().doneMin - plannedSessions() * S.minutes) / S.minutes;
}
function dueReviews() {
  var t = today();
  return Object.keys(S.rev)
    .map(function (id) {
      return { id: id, r: S.rev[id] };
    })
    .filter(function (x) {
      return (
        x.r.due <= t &&
        ITEMS.some(function (i) {
          return i.id === x.id;
        })
      );
    })
    .sort(function (a, b) {
      return a.r.due < b.r.due ? -1 : 1;
    });
}
function nextSession(from) {
  for (var i = 1; i <= 7; i++) {
    var d = addDays(from, i);
    if (S.days.includes(parse(d).getDay())) return d;
  }
  return null;
}
function reminders() {
  var out = [],
    t = today(),
    now = new Date(),
    isStudy = S.days.includes(now.getDay()),
    acts = S.log[t] || 0;
  var hm = S.time.split(":").map(Number),
    start = new Date(now.getFullYear(), now.getMonth(), now.getDate(), hm[0], hm[1]);
  var streak = calcStreak(),
    next = nextItem();
  if (!next) {
    out.push({
      k: "good",
      h: "Path complete",
      p:
        S.path === "F"
          ? "Track 1 is finished. Switch your study path to Track 2 for the advanced material."
          : "Every lesson and project on your path is ticked off. Keep your reviews going and start your next project.",
    });
  } else if (t < S.startDate) {
    out.push({
      k: "info",
      h: "Your plan starts " + fmtDate(S.startDate),
      p: "First up: " + next.id + " " + next.t + ".",
    });
  } else if (isStudy) {
    if (acts) {
      out.push({
        k: "good",
        h: "Today is logged",
        p:
          "You have recorded " +
          acts +
          " " +
          (acts === 1 ? "item" : "items") +
          " today." +
          (streak > 1 ? " Streak: " + streak + " study days." : ""),
      });
    } else if (now < start) {
      out.push({
        k: "info",
        h: "Session today at " + S.time,
        p: S.minutes + " min planned. Next up: " + next.id + " " + next.t + ".",
        a: { label: "Open next lesson", act: "open", id: next.id },
      });
    } else {
      out.push({
        k: "warn",
        h: "Your " + S.time + " session time has passed",
        p:
          "Nothing is logged yet today." +
          (streak >= 3 ? " Your " + streak + "-day streak is on the line." : "") +
          " One exercise counts.",
        a: { label: "Open next lesson", act: "open", id: next.id },
      });
    }
  } else {
    var ns = nextSession(t);
    out.push({
      k: "info",
      h: "Rest day",
      p: ns
        ? "Next session " + fmtDate(ns) + " at " + S.time + "."
        : "No study days are selected. Choose some with Edit schedule.",
    });
  }
  var due = dueReviews();
  if (due.length) {
    var late = due.filter(function (x) {
      return x.r.due < t;
    }).length;
    out.push({
      k: late ? "warn" : "info",
      h: due.length + (due.length === 1 ? " review due" : " reviews due"),
      p: late
        ? late + " overdue. Reviews take about ten minutes each and keep older lessons from fading."
        : "Ten minutes each, best done before new material.",
      a: { label: "Go to reviews", act: "reviews" },
    });
  }
  var ahead = sessionsAhead();
  if (next && t >= S.startDate && ahead <= -2) {
    out.push({
      k: "warn",
      h: "Behind plan by about " + Math.round(-ahead) + " sessions",
      p: "Add a study day or raise minutes per session. The projected finish already reflects where you are.",
      a: { label: "Adjust schedule", act: "sched" },
    });
  }
  return out;
}

/* ---------- views ---------- */
function bar(p) {
  return '<div class="bar"><i style="width:' + Math.max(0, Math.min(100, p)) + '%"></i></div>';
}

function exTag(e) {
  if (!S.ex[e.id]) return "";
  return S.peek[e.id]
    ? '<span class="tag peek">used solution</span>'
    : '<span class="tag ok">solved unaided</span>';
}
/* SKEL:BEGIN */
function skelLine(l, lang) {
  var m = /^(\s*)(.*?)\s*$/.exec(l),
    ind = m[1],
    s = m[2],
    B = "___",
    r;
  if (!s || /^(#|\/\/)/.test(s)) return l;
  s = s.replace(lang === "rust" ? /\s+\/\/.*$/ : /\s+#(?![^"']*["']\s*[),]).*$/, "");
  if (lang === "rust") {
    if (
      (r = /^(.*?=>\s*|.*?=\s*)(match|if|while)\s+.+?(\s*\{)$/.exec(s)) &&
      !/^(for|if|while|match)\b/.test(s)
    )
      return ind + r[1] + r[2] + " " + B + r[3];
    if ((r = /^(let\s+.+?=\s*).+?(\s+else\s*\{)$/.exec(s))) return ind + r[1] + B + r[2];
    if (
      /^(pub(\([^)]*\))?\s+)?(fn|struct|enum|impl|trait|mod|use|type|const|static)\b/.test(s) &&
      !/^(pub\s+)?(const|static)\b.*=/.test(s)
    )
      return l;
    if (/^#\[|^[{}()\];,]+$|^\}\s*else\s*\{$|^loop\s*\{$|^else\s*\{$/.test(s)) return l;
    if (/^(pub\s+)?\w+\s*:\s*[^=]+,$/.test(s)) return l;
    if ((r = /^(for\s+.+?\s+in\s+)(.+?)(\s*\{)$/.exec(s))) return ind + r[1] + B + r[3];
    if ((r = /^((?:\}\s*else\s+)?(?:if|while|match)(?:\s+let\s+.+?=)?\s+)(.+?)(\s*\{)$/.exec(s)))
      return ind + r[1] + B + r[3];
    if ((r = /^((?:pub\s+)?(?:let|const|static)\s+(?:mut\s+)?[^=]+?=\s*)(.+?)(;?)$/.exec(s)))
      return ind + r[1] + B + r[3];
    if ((r = /^(.+?=>\s*)(.+?)(,?)$/.exec(s))) return ind + r[1] + (/\{$/.test(r[2]) ? "{" : B) + r[3];
    if ((r = /^([\w.[\]*]+\s*(?:[-+*/%]?=)\s*)(.+?)(;?)$/.exec(s)) && !/==/.test(r[1]))
      return ind + r[1] + B + r[3];
    if ((r = /^(return\s+)(.+?)(;?)$/.exec(s))) return ind + r[1] + B + r[3];
    if ((r = /^([\w:]+!?\()(.*)(\);?)$/.exec(s))) return ind + r[1] + B + r[3];
    return ind + B + (/;$/.test(s) ? ";" : "");
  }
  if (/^(def|class)\s/.test(s) || /^(import|from)\s/.test(s) || /^@/.test(s)) return l;
  if (/^(else|try|finally)\s*:$/.test(s)) return l;
  if (/^except\b.*:$/.test(s)) return l;
  if ((r = /^(for\s+.+?\s+in\s+)(.+?)(:)$/.exec(s))) return ind + r[1] + B + r[3];
  if ((r = /^((?:if|elif|while|with)\s+)(.+?)(:)$/.exec(s))) return ind + r[1] + B + r[3];
  if ((r = /^(return\s+|yield\s+|raise\s+|assert\s+)(.+)$/.exec(s))) return ind + r[1] + B;
  if ((r = /^([\w.,\s[\]]+?\s*(?:[-+*/%]|\/\/|\*\*)?=\s*)(.+)$/.exec(s)) && !/==/.test(r[1]))
    return ind + r[1] + B;
  if ((r = /^([\w.]+\()(.*)(\))$/.exec(s))) return ind + r[1] + B + r[3];
  return ind + B;
}
function skelBlock(e, c) {
  var sk = S.skel && S.skel[e.id];
  if (sk == null) return "";
  var lines = String(c.solution || "")
      .replace(/\s+$/, "")
      .split("\n"),
    lang = c.lang === "rust" ? "rust" : "python";
  var real = lines
    .map(function (l, k) {
      return { k: k, same: !l.trim() || skelLine(l, lang) === l };
    })
    .filter(function (x) {
      return !x.same;
    });
  var shown = Math.min(sk, real.length),
    upto = shown ? real[shown - 1].k : -1;
  var txt = lines
    .map(function (l, k) {
      return k <= upto ? l : skelLine(l, lang);
    })
    .join("\n");
  var cls = (typeof LANG !== "undefined" && LANG[lang]) || lang;
  return (
    '<div class="skel"><h4>The shape of the answer</h4><p class="note">Each <code>___</code> is a part for you to fill in. Reveal one line at a time only if you need to.</p>' +
    '<div class="code"><pre><code class="language-' +
    cls +
    '">' +
    esc(txt) +
    "</code></pre></div>" +
    (shown < real.length
      ? '<div class="row"><button type="button" class="btn small" data-act="skel" data-id="' +
        e.id +
        '">Reveal the next line (' +
        (shown + 1) +
        " of " +
        real.length +
        ")</button></div>"
      : '<p class="note">That is the whole answer. Type it in yourself rather than copying: it sticks better.</p>') +
    "</div>"
  );
}
/* SKEL:END */
function exHelp(i, e) {
  var c = exC(i.id, e.id);
  if (!c) return "";
  var hs = c.hints || [],
    n = Math.min(S.hint[e.id] || 0, hs.length),
    out = '<div class="help">';
  if (n)
    out +=
      '<ol class="hints">' +
      hs
        .slice(0, n)
        .map(function (h, k) {
          return "<li><b>Hint " + (k + 1) + "</b>" + esc(h) + "</li>";
        })
        .join("") +
      "</ol>";
  var open = shownSol.has(e.id);
  out += '<div class="row">';
  if (n < hs.length)
    out +=
      '<button type="button" class="btn small" data-act="hint" data-id="' +
      e.id +
      '">' +
      (n ? "Next hint" : "Show a hint") +
      " (" +
      (n + 1) +
      " of " +
      hs.length +
      ")</button>";
  if (n >= hs.length && !(S.skel && S.skel[e.id] != null) && c.solution)
    out +=
      '<button type="button" class="btn small" data-act="skel" data-id="' +
      e.id +
      '">Show the shape of the answer</button>';
  out +=
    '<button type="button" class="btn small" data-act="sol" data-id="' +
    e.id +
    '" aria-expanded="' +
    open +
    '">' +
    (open ? "Hide solution" : S.peek[e.id] ? "Show solution again" : "Show solution") +
    "</button></div>";
  out += skelBlock(e, c);
  if (open) {
    out +=
      '<div class="sol"><h4>Solution</h4>' +
      codeBlock(c.solution, c.lang, "ex|" + i.id + "|" + e.id, c.lang) +
      (c.explain ? '<p class="why">' + esc(c.explain) + "</p>" : "") +
      "</div>";
  }
  return out + "</div>";
}
/* TRYLOCK:BEGIN */
function tryLocked(key, x) {
  return tryBlock(key, x)
    ? '<p class="note try-locked">&#128274; Try it opens once you answer the quick check below, so running the code doesn\'t give the answer away.</p>'
    : "";
}
/* TRYLOCK:END */
function exampleBlock(i) {
  var c = lessonC(i.id);
  if (!c || !c.example) return "";
  var x = c.example;
  return (
    '<section class="eg"><h4>Worked example' +
    (DEEP[i.id] ? " 1" : "") +
    "</h4>" +
    (x.title ? '<p class="egt">' + esc(x.title) + "</p>" : "") +
    codeBlock(x.code, x.lang, "eg|" + i.id, x.lang) +
    (x.lang === "rust" && !/^\s*\/\/ --- /m.test(x.code)
      ? '<div class="row"><a class="btn small" href="' +
        esc(playUrl(x.code)) +
        '" target="_blank" rel="noopener">Open example in Rust Playground</a></div>'
      : "") +
    (outHidden(i.id) ? tryLocked("eg|" + i.id, x) : tryBlock("eg|" + i.id, x)) +
    (x.output
      ? outHidden(i.id)
        ? '<div class="out hidout"><h4 style="margin-bottom:4px">Output</h4><p class="note">Hidden until you answer the quick check below. <button type="button" class="linkbtn" data-act="showout" data-id="' +
          i.id +
          '">Show it now</button></p></div>'
        : '<div class="out"><h4 style="margin-bottom:4px">' +
          (x.sample ? "Sample output" : "Output") +
          "</h4><pre>" +
          esc(x.output) +
          "</pre></div>"
      : "") +
    (x.note ? '<p class="note">' + esc(x.note) + "</p>" : "") +
    "</section>"
  );
}
function exChecks(i, mini) {
  return i.ex
    .map(function (e) {
      return (
        '<li><label class="chk"><input type="checkbox" data-act="ex" data-id="' +
        e.id +
        '"' +
        (S.ex[e.id] ? " checked" : "") +
        "><span><b>" +
        esc(e.t) +
        "</b>" +
        (mini ? "" : exTag(e)) +
        "</span></label>" +
        (mini
          ? ""
          : promptHtml(e.p) +
            (REVIEW[e.id] ? reviewBanner(e) : exHelp(i, e)) +
            checklistBlock(i, e) +
            editorBlock(i, e)) +
        "</li>"
      );
    })
    .join("");
}
function bookLabel(m) {
  if (m.track === "P")
    return (m.id.charAt(0) === "q" ? "QA and security" : "Web and systems") + " portfolio project";
  if (m.track === "A") return "roadmap.sh topic";
  return "Book chapter " + m.book;
}
function recapBlock(m) {
  var r = RECAP[m.id];
  if (!r) return "";
  var isProj = m.id.charAt(0) === "p" || m.track === "P";
  var out = '<section class="recap"><h3>' + (isProj ? "Project recap" : "Chapter recap") + "</h3>";
  if (r.summary && r.summary.length)
    out +=
      '<ul class="rsum">' +
      r.summary
        .map(function (s) {
          return "<li>" + esc(s) + "</li>";
        })
        .join("") +
      "</ul>";
  if (r.functions && r.functions.length) {
    out +=
      '<h4 class="lbl">' +
      (isProj ? "Tools used" : "New in this chapter") +
      '</h4><div class="ftab"><table><tbody>' +
      r.functions
        .map(function (f) {
          return "<tr><td><code>" + esc(f[0]) + "</code></td><td>" + esc(f[1] || "") + "</td></tr>";
        })
        .join("") +
      "</tbody></table></div>";
  }
  if (r.explore && r.explore.length)
    out +=
      '<h4 class="lbl">Further exploration</h4><ul class="rsum">' +
      r.explore
        .map(function (s) {
          return "<li>" + esc(s) + "</li>";
        })
        .join("") +
      "</ul>";
  if (r.repo || (r.cv && r.cv.length)) {
    out +=
      '<div class="cvbox"><h4 class="lbl">For your GitHub and CV</h4>' +
      (r.repo ? "<p>Suggested repository: <code>github.com/your-name/" + esc(r.repo) + "</code></p>" : "") +
      (r.cv && r.cv.length
        ? '<ul class="rsum">' +
          r.cv
            .map(function (c) {
              return "<li>" + esc(c) + "</li>";
            })
            .join("") +
          '</ul><div class="row"><button type="button" class="btn small" data-act="copy" data-key="cv|' +
          m.id +
          '">Copy CV bullets</button><span class="note">Replace the bracketed numbers with your own results.</span></div>'
        : "") +
      "</div>";
  }
  if (r.next) out += '<p class="rnext"><b>What now?</b> ' + esc(r.next) + "</p>";
  return out + "</section>";
}
function unaided() {
  var n = 0,
    t = 0;
  ITEMS.forEach(function (i) {
    i.ex.forEach(function (e) {
      if (S.ex[e.id]) {
        t++;
        if (!S.peek[e.id]) n++;
      }
    });
  });
  return { n: n, t: t };
}

function weekPanel() {
  var t = today(),
    dow = (parse(t).getDay() + 6) % 7,
    mon = addDays(t, -dow),
    sun = addDays(mon, 6);
  var cells = "",
    planned = 0,
    sessions = 0,
    items = 0,
    lastItems = 0;
  for (var k = 0; k < 7; k++) {
    var d = addDays(mon, k),
      wd = parse(d).getDay(),
      pl = S.days.includes(wd),
      c = S.log[d] || 0;
    if (pl) planned++;
    if (c) {
      sessions++;
      items += c;
    }
    var st = c
      ? "done"
      : d > t
        ? pl
          ? "up"
          : "rest"
        : d === t
          ? pl
            ? "today"
            : "rest"
          : pl
            ? "missed"
            : "rest";
    var tip = {
      done: c + (c === 1 ? " item" : " items") + " logged",
      up: "Study day ahead",
      rest: "Rest day",
      today: "Study day today, nothing logged yet",
      missed: "Study day missed",
    }[st];
    cells +=
      '<li class="wd ' +
      st +
      '" title="' +
      esc(fmtDate(d) + ": " + tip) +
      '"><span>' +
      DAYS_SHORT[wd].charAt(0) +
      "</span><i></i></li>";
  }
  for (var j = 1; j <= 7; j++) lastItems += S.log[addDays(mon, -j)] || 0;
  var mins = ITEMS.filter(function (i) {
    var d = S.done[i.id];
    return d && d >= mon && d <= sun;
  }).reduce(function (a, i) {
    return a + i.min;
  }, 0);
  var cmp = lastItems
    ? items >= lastItems
      ? "Up from " + lastItems + " last week"
      : "Last week: " + lastItems
    : "";
  return (
    '<section class="panel week" aria-label="This week"><div class="wk-h"><h2>This week</h2><ol class="wdays">' +
    cells +
    "</ol></div>" +
    '<dl class="wk-s"><div><dt>Sessions</dt><dd>' +
    sessions +
    " <small>of " +
    planned +
    " planned</small></dd></div>" +
    "<div><dt>Lesson time completed</dt><dd>" +
    fmtMin(mins) +
    "</dd></div>" +
    "<div><dt>Items finished</dt><dd>" +
    items +
    (cmp ? " <small>" + esc(cmp) + "</small>" : "") +
    "</dd></div></dl></section>"
  );
}

function viewControl() {
  var t = today(),
    st = stats(),
    next = nextItem();
  var due = dueReviews(),
    streak = calcStreak(),
    proj = projection(),
    ahead = sessionsAhead();
  var doy = Math.floor((parse(t) - new Date(parse(t).getFullYear(), 0, 0)) / 864e5);
  var zen = ZEN[doy % ZEN.length];
  var rem = reminders()
    .map(function (r) {
      return (
        '<li data-k="' +
        r.k +
        '"><div><b>' +
        esc(r.h) +
        "</b><span>" +
        esc(r.p) +
        "</span></div>" +
        (r.a
          ? '<button class="btn small" data-act="' +
            r.a.act +
            '"' +
            (r.a.id ? ' data-id="' + esc(r.a.id) + '"' : "") +
            (r.a.view ? ' data-view="' + r.a.view + '"' : "") +
            ">" +
            esc(r.a.label) +
            "</button>"
          : "") +
        "</li>"
      );
    })
    .join("");
  var nextHtml;
  if (next) {
    nextHtml =
      '<article class="panel next"><p class="eyebrow">Up next &middot; ' +
      esc(trackName(next.mod.track)) +
      " &middot; " +
      esc(next.mod.t) +
      "</p><h2>" +
      esc(next.id + " " + next.t) +
      '</h2><div class="row" style="margin-bottom:8px">' +
      lvDots(next.lv, true) +
      '<span class="muted mono" style="font-size:.78rem">' +
      esc(bookLabel(next.mod)) +
      '</span></div><p class="learn">' +
      esc(next.learn) +
      '</p><ul class="mini">' +
      exChecks(next, true) +
      '</ul><div class="row"><button class="btn primary" data-act="open" data-id="' +
      esc(next.id) +
      '">Open lesson</button><span class="muted mono">' +
      fmtMin(next.min) +
      " &middot; " +
      exDone(next) +
      "/" +
      next.ex.length +
      " exercises</span></div></article>";
  } else {
    nextHtml =
      '<article class="panel next"><p class="eyebrow">All done</p><h2>You finished your path</h2><p class="learn">' +
      (S.path === "F"
        ? "Switch your study path to include Track 2 to keep going."
        : "Build something new, keep your reviews going, and teach one topic to someone else.") +
      "</p></article>";
  }
  var revHtml = due.length
    ? '<ul class="revs">' +
      due
        .map(function (x) {
          var it = ITEMS.find(function (i) {
              return i.id === x.id;
            }),
            late = diffDays(t, x.r.due);
          return (
            "<li><div><b>" +
            esc(it.id + " " + it.t) +
            '</b><br><span class="muted" style="font-size:.88rem">Rebuild &ldquo;' +
            esc(it.ex[0].t) +
            "&rdquo; from a blank file, then skim your notes.</span>" +
            (late > 0
              ? '<br><span class="late">' + late + (late === 1 ? " day" : " days") + " overdue</span>"
              : "") +
            '</div><div class="row">' +
            revStartBtn(it) +
            '<button class="btn small" data-act="review" data-id="' +
            esc(it.id) +
            '">Reviewed</button></div></li>'
          );
        })
        .join("") +
      "</ul>"
    : '<p class="muted" style="margin-top:8px">Nothing due. A review appears a day after you complete a lesson, then again after 3, 7, 14 and 30 days.</p>';
  var showTrack = next ? next.mod.track : S.path === "A" ? "A" : "F";
  var mods = M.filter(function (m) {
    return m.track === showTrack;
  })
    .map(function (m) {
      var d = m.items.filter(function (i) {
          return S.done[i.id];
        }).length,
        p = Math.round((d / m.items.length) * 100);
      var mp = modPoints(m);
      return (
        '<li><button data-act="openmod" data-id="' +
        m.id +
        '"><span class="n">' +
        m.n +
        "</span><span>" +
        esc(m.t) +
        '</span><span class="c">' +
        d +
        "/" +
        m.items.length +
        " &middot; " +
        mp.got +
        " pts</span>" +
        bar(p) +
        "</button></li>"
      );
    })
    .join("");
  var paceTxt =
    ahead >= 0.5
      ? "Ahead of plan by about " + Math.round(ahead * 2) / 2 + " sessions."
      : ahead <= -0.5
        ? "Behind plan by about " + Math.round(-ahead * 2) / 2 + " sessions."
        : "On plan.";
  var pathSel =
    '<div class="field"><label for="set-path">Study path</label><select id="set-path">' +
    [
      ["FAP", "Tracks 1, 2, then 3"],
      ["FA", "Tracks 1 and 2"],
      ["F", "Track 1 only (Foundations)"],
      ["A", "Track 2 only (Advanced)"],
      ["AP", "Tracks 2 and 3"],
      ["P", "Track 3 only (Portfolio)"],
    ]
      .map(function (o) {
        return (
          '<option value="' + o[0] + '"' + (S.path === o[0] ? " selected" : "") + ">" + o[1] + "</option>"
        );
      })
      .join("") +
    "</select></div>";
  var lvRows = "";
  for (var lv = 1; lv <= 5; lv++) {
    var all = ITEMS.filter(function (i) {
        return i.lv === lv;
      }),
      dn = all.filter(function (i) {
        return S.done[i.id];
      }).length;
    var parts = [
      ["F", "Track 1"],
      ["A", "Track 2"],
      ["P", "Track 3"],
    ]
      .map(function (t) {
        var n = all.filter(inTrack(t[0])).length;
        return n ? n + " in " + t[1] : "";
      })
      .filter(Boolean)
      .join(", ");
    lvRows +=
      '<li><button data-act="lvgo" data-v="' +
      lv +
      '"><span class="lvh">' +
      lvDots(lv, true) +
      '<span class="c">' +
      dn +
      "/" +
      all.length +
      "</span></span>" +
      bar(all.length ? (dn / all.length) * 100 : 0) +
      '<span class="lvd">' +
      esc(LEVEL_DESC[lv]) +
      ". " +
      parts +
      ".</span></button></li>";
  }
  var curLv = next ? next.lv : 0;
  return (
    '<div class="head"><div><p class="eyebrow">' +
    esc(fmtDateLong(t)) +
    '</p><h1>Today</h1></div><p class="zen">&ldquo;' +
    esc(zen) +
    "&rdquo;<small>Rust tip of the day</small></p></div>" +
    '<dl class="stats"><div><dt>GPA</dt><dd>' +
    (function () {
      var g = gpa();
      return g.gpa != null ? g.gpa.toFixed(2) : "\u2014";
    })() +
    "</dd></div><div><dt>Streak</dt><dd>" +
    streak +
    (streak === 1 ? " day" : " days") +
    "</dd></div><div><dt>Items done</dt><dd>" +
    st.done +
    " / " +
    st.total +
    "</dd></div><div><dt>Current level</dt><dd>" +
    (curLv ? curLv + " &middot; " + LEVELS[curLv] : "Done") +
    "</dd></div><div><dt>Projected finish</dt><dd>" +
    (proj ? esc(fmtFinish(proj)) : next ? "Set a schedule" : "Done") +
    "</dd></div></dl>" +
    weekPanel() +
    weeklyReport() +
    '<div class="cols"><div class="stack">' +
    (rem
      ? '<section class="panel remp"><h2>Needs attention</h2><ul class="rem">' + rem + "</ul></section>"
      : "") +
    nextHtml +
    planPanel() +
    '<section class="panel" id="reviews"><h2>Reviews due</h2>' +
    revHtml +
    "</section>" +
    fcPanel() +
    mistakesPanel() +
    '<section class="panel"><h2>Difficulty</h2><p class="note">Every lesson is rated from 1 to 5. Pick a level to see its lessons.</p><ul class="lvlist">' +
    lvRows +
    "</ul></section></div>" +
    '<div class="stack"><section class="panel"><div class="row" style="justify-content:space-between;align-items:flex-start"><div><p class="eyebrow">Your path</p><p class="big">' +
    st.pct +
    "%</p></div>" +
    pathSel +
    '</div><div style="margin-top:10px">' +
    bar(st.pct) +
    '</div><p class="note" style="margin-top:8px">' +
    fmtMin(st.doneMin) +
    " of " +
    fmtMin(st.totalMin) +
    ". " +
    esc(paceTxt) +
    (function () {
      var u = unaided();
      return u.t ? " " + u.n + " of " + u.t + " exercises solved without opening the solution." : "";
    })() +
    '</p><p class="eyebrow" style="margin-top:14px">' +
    esc(trackName(showTrack)) +
    '</p><ul class="mods">' +
    mods +
    "</ul></section>" +
    "</div></div>"
  );
}

function itemBody(i) {
  var ed = exDone(i),
    all = ed === i.ex.length;
  var btn = S.done[i.id]
    ? '<button class="btn" data-act="complete" data-id="' +
      i.id +
      '">Mark as not done</button><span class="note">Completed ' +
      esc(fmtDate(S.done[i.id])) +
      "</span>"
    : '<button class="btn' +
      (all ? " primary" : "") +
      '" data-act="complete" data-id="' +
      i.id +
      '">' +
      (all ? "All exercises done. Mark complete" : "Mark complete") +
      "</button>";
  return (
    '<div class="row">' +
    lvDots(i.lv, true) +
    '<span class="note">' +
    esc(LEVEL_DESC[i.lv]) +
    '</span><button type="button" class="linkbtn focusbtn" data-act="focus" data-id="' +
    i.id +
    '">' +
    (FOCUS === i.id ? "Leave focus mode" : "Focus mode") +
    '</button></div><p class="muted">' +
    esc(i.learn) +
    "</p>" +
    deepIntro(i) +
    exampleBlock(i) +
    quickChecks(i) +
    deepExamples(i) +
    deepOutro(i) +
    '<h4 class="lbl" style="margin:0">Exercises</h4><ol class="exlist" style="list-style:none;margin:0;padding:0">' +
    exChecks(i, false) +
    "</ol>" +
    askBlock(i) +
    '<label class="nlabel"><span class="lbl">Notes</span><textarea data-note="' +
    i.id +
    '" placeholder="What tripped you up? What would you tell yourself next time?">' +
    esc(S.notes[i.id] || "") +
    "</textarea></label>" +
    '<div class="row endrow">' +
    btn +
    nextLessonBtn(i) +
    "</div>"
  );
}
var TRACK_INTRO = {
  F: "Follows The Rust Programming Language chapter by chapter (the official book, printed as the 3rd edition and covering the Rust 2024 edition), from installing Rust to the final multithreaded web server. Every lesson ends with an autograded practice problem written as a specification, every chapter ends with a recap, and chapters 2, 12 and 21 are the book's projects.",
  P: "Six projects to publish on GitHub and list on your CV: three QA and security tools that build on your testing background, and three web and systems projects. Each ends with tests, CI, a README and CV bullets with a suggested repository name. They assume Track 1 and Track 2 up to A10.",
  A: "The roadmap.sh/rust curriculum: the standard collections, ownership and lifetimes in depth, error design, traits and type-level programming, Cargo and docs, concurrency and atomics, async with Tokio, macros, testing and profiling, and the crate ecosystem. It fits best after Track 1 chapter 16. Module A01 is a fast review you can use as a self-test, and A13 turns it all into job-ready evidence: CI, Rust inside Python, the testing toolbox, flaky tests and interview practice.",
};
function viewCurriculum() {
  var tr = ["F", "A", "P"].indexOf(S.track) >= 0 ? S.track : "F",
    lf = S.lvf || 0;
  var trItems = ITEMS.filter(inTrack(tr));
  var trMin = trItems.reduce(function (a, i) {
    return a + i.min;
  }, 0);
  var shown = 0;
  var mods = M.filter(function (m) {
    return m.track === tr;
  })
    .map(function (m) {
      var vis = m.items.filter(function (i) {
        return !lf || i.lv === lf;
      });
      if (!vis.length) return "";
      shown += vis.length;
      var d = m.items.filter(function (i) {
          return S.done[i.id];
        }).length,
        p = Math.round((d / m.items.length) * 100),
        mp = modPoints(m);
      var res = m.res
        .map(function (r) {
          return '<a href="' + esc(r[1]) + '" target="_blank" rel="noopener">' + esc(r[0]) + "</a>";
        })
        .join("");
      var isOpen = openItems.has(m.id) || !!lf;
      var items = vis
        .map(function (i) {
          var ed = exDone(i),
            state = S.done[i.id] ? "done" : ed ? "part" : "todo";
          var io = openItems.has(i.id);
          return (
            '<details class="item' +
            (i.kind === "project" ? " proj" : "") +
            '" data-item="' +
            i.id +
            '"' +
            (io ? " open" : "") +
            '><summary><span class="dot ' +
            state +
            '"></span><span class="iid">' +
            i.id +
            '</span><span class="ttl" role="heading" aria-level="3">' +
            esc(i.t) +
            '</span><span class="imeta">' +
            lvDots(i.lv, false) +
            "<span>" +
            fmtMin(i.min) +
            " &middot; " +
            ed +
            "/" +
            i.ex.length +
            "</span></span></summary>" +
            '<div class="ibody" data-body="' +
            i.id +
            '">' +
            (io ? itemBody(i) : "") +
            "</div></details>"
          );
        })
        .join("");
      return (
        '<details class="mod" data-mod="' +
        m.id +
        '"' +
        (isOpen ? " open" : "") +
        '><summary><span class="mid">' +
        m.n +
        '</span><span class="mt" role="heading" aria-level="2">' +
        esc(m.t) +
        '<span class="bk">' +
        esc(bookLabel(m)) +
        " &middot; " +
        esc(lvRange(m.items)) +
        '</span></span><span class="mp">' +
        d +
        "/" +
        m.items.length +
        '<span class="mpts" title="Points: tests passed, exercises finished and quick checks answered correctly">' +
        mp.got +
        "/" +
        mp.tot +
        " pts</span></span>" +
        bar(p) +
        '</summary><div class="modbody"><p class="goal">' +
        esc(m.goal) +
        '</p><p class="ptsline"><b>' +
        mp.got +
        " of " +
        mp.tot +
        ' points</b> &middot; one point per passed test and right quick-check answer, two per finished exercise without tests</p><div class="reading"><span class="lbl">Reading</span>' +
        res +
        "</div>" +
        items +
        (lf ? "" : quizBlock(m) + recapBlock(m)) +
        "</div></details>"
      );
    })
    .join("");
  var seg =
    '<div class="seg" role="group" aria-label="Track">' +
    ["F", "A", "P"]
      .map(function (k) {
        var its = ITEMS.filter(inTrack(k)),
          dn = its.filter(function (i) {
            return S.done[i.id];
          }).length;
        return (
          '<button type="button" data-act="track" data-v="' +
          k +
          '" aria-pressed="' +
          (tr === k) +
          '"><b>' +
          esc(trackName(k)) +
          "</b><small>" +
          { F: "The Rust Book", A: "roadmap.sh/rust", P: "GitHub and CV projects" }[k] +
          " &middot; " +
          its.length +
          " lessons &middot; " +
          esc(lvRange(its)) +
          " &middot; " +
          dn +
          " done</small></button>"
        );
      })
      .join("") +
    "</div>";
  var chips =
    '<div class="lvchips" role="group" aria-label="Difficulty filter"><span class="lbl">Difficulty</span>' +
    '<button type="button" data-act="lvf" data-v="0" aria-pressed="' +
    !lf +
    '">All</button>' +
    [1, 2, 3, 4, 5]
      .map(function (lv) {
        var n = trItems.filter(function (i) {
          return i.lv === lv;
        }).length;
        return (
          '<button type="button" data-act="lvf" data-v="' +
          lv +
          '" aria-pressed="' +
          (lf === lv) +
          '"' +
          (n ? "" : " disabled") +
          ">" +
          lvDots(lv, false) +
          "<span>" +
          lv +
          " " +
          LEVELS[lv] +
          '</span><span class="n">' +
          n +
          "</span></button>"
        );
      })
      .join("") +
    "</div>";
  return (
    '<div class="intro"><div><h1>Curriculum</h1><p class="muted">Three tracks and a 1 to 5 difficulty scale. Try each exercise first, open hints one at a time, and open the solution last.</p></div><button class="btn primary" data-act="jump">Jump to next lesson</button></div>' +
    seg +
    '<p class="note trintro">' +
    esc(TRACK_INTRO[tr]) +
    " " +
    trItems.length +
    " lessons, about " +
    Math.round(trMin / 60) +
    " hours.</p>" +
    chips +
    (lf
      ? '<p class="note" style="margin:0 0 12px">Showing ' +
        shown +
        " level " +
        lf +
        " lessons in " +
        esc(trackName(tr)) +
        '. <button type="button" class="linkbtn" data-act="lvf" data-v="0">Show all levels</button></p>'
      : "") +
    (mods || '<p class="muted">No lessons at this level in this track.</p>')
  );
}

function firstStudyDate() {
  var d = S.startDate > today() ? S.startDate : today();
  for (var i = 0; i < 14; i++) {
    if (S.days.includes(parse(d).getDay())) return d;
    d = addDays(d, 1);
  }
  return null;
}
function fmtLocal(dt) {
  return (
    dt.getFullYear() +
    pad(dt.getMonth() + 1) +
    pad(dt.getDate()) +
    "T" +
    pad(dt.getHours()) +
    pad(dt.getMinutes()) +
    "00"
  );
}
function fold(line) {
  var out = [];
  while (line.length > 73) {
    out.push(line.slice(0, 73));
    line = " " + line.slice(73);
  }
  out.push(line);
  return out.join("\r\n");
}
function icsText() {
  var first = firstStudyDate();
  if (!first) return "";
  var hm = S.time.split(":").map(Number),
    a = parse(first);
  a.setHours(hm[0], hm[1], 0, 0);
  var b = new Date(a.getTime());
  b.setMinutes(b.getMinutes() + S.minutes);
  var byday = DAYS_ORDER.filter(function (d) {
    return S.days.includes(d);
  })
    .map(function (d) {
      return ICS_DAY[d];
    })
    .join(",");
  var stamp = new Date()
    .toISOString()
    .replace(/[-:]/g, "")
    .replace(/\.\d+Z$/, "Z");
  var lines = [
    "BEGIN:VCALENDAR",
    "VERSION:2.0",
    "PRODID:-//Rust Course//EN",
    "CALSCALE:GREGORIAN",
    "BEGIN:VEVENT",
    "UID:rust-study-" + first + "@rust-course",
    "DTSTAMP:" + stamp,
    "DTSTART:" + fmtLocal(a),
    "DTEND:" + fmtLocal(b),
    "RRULE:FREQ=WEEKLY;BYDAY=" + byday,
    "SUMMARY:Rust study session",
    "DESCRIPTION:Open your Rust Course. Do your due reviews first, then the next lesson.",
    "BEGIN:VALARM",
    "TRIGGER:-PT10M",
    "ACTION:DISPLAY",
    "DESCRIPTION:Rust study session in 10 minutes",
    "END:VALARM",
    "END:VEVENT",
    "END:VCALENDAR",
  ];
  return lines.map(fold).join("\r\n") + "\r\n";
}

var schedOpen = false;
function planSessions(n) {
  var t = today(),
    out = [];
  var q = [],
    pi = pathItems();
  pi.forEach(function (i, idx) {
    if (!S.done[i.id]) {
      var f = i.ex.length ? exDone(i) / i.ex.length : 0;
      q.push({ it: i, rem: Math.max(10, Math.round(i.min * (1 - f))), started: exDone(i) > 0 });
    }
    var nx = pi[idx + 1];
    if (!nx || nx.mod.id !== i.mod.id) {
      var m = i.mod,
        c = courseOf(m.id);
      if (
        (QUIZ[m.id] || []).some(function (x) {
          return x.pool === "quiz";
        }) &&
        !(S.quiz && S.quiz[m.id])
      )
        q.push({ quiz: m, rem: 15, started: false });
      if (c && !c.studio) {
        var mi = c.mods.indexOf(m.id),
          half = Math.ceil(c.mods.length / 2) - 1;
        if (mi === half && c.mods.length > 1 && !(S.exam && S.exam[c.code + "-mid"])) {
          var dm = examDef(c, "mid");
          if (dm.pool.length) q.push({ exam: c, which: "mid", rem: dm.minutes, started: false });
        }
        if (mi === c.mods.length - 1 && !(S.exam && S.exam[c.code + "-final"])) {
          var df = examDef(c, "final");
          if (df.pool.length) q.push({ exam: c, which: "final", rem: df.minutes, started: false });
        }
      }
    }
  });
  var revs = Object.keys(S.rev)
    .map(function (id) {
      return {
        id: id,
        due: S.rev[id].due,
        it: ITEMS.find(function (i) {
          return i.id === id;
        }),
      };
    })
    .filter(function (x) {
      return x.it;
    })
    .sort(function (a, b) {
      return a.due < b.due ? -1 : 1;
    });
  var used = {},
    d = S.startDate > t ? S.startDate : t;
  for (var k = 0; k < 60 && out.length < n; k++, d = addDays(d, 1)) {
    if (!S.days.includes(parse(d).getDay())) continue;
    var cap = S.minutes,
      rows = [],
      nr = 0;
    revs.forEach(function (r) {
      if (!used[r.id] && r.due <= d && nr < 3 && cap >= 20) {
        used[r.id] = 1;
        nr++;
        cap -= 10;
        rows.push({ it: r.it, min: 10, kind: "review" });
      }
    });
    while (cap > 0 && q.length) {
      var h = q[0];
      if (cap < 15 && h.rem > cap) break;
      var take = Math.min(h.rem, cap);
      if (h.quiz || h.exam) {
        if (h.rem > cap && rows.length) break;
        take = h.rem;
        rows.push({ quiz: h.quiz, exam: h.exam, which: h.which, min: take, kind: h.quiz ? "quiz" : "exam" });
        h.rem = 0;
        cap = Math.max(0, cap - take);
        q.shift();
        continue;
      }
      rows.push({
        it: h.it,
        min: take,
        kind: take < h.rem ? (h.started ? "continue" : "start") : h.started ? "finish" : "lesson",
      });
      h.rem -= take;
      h.started = true;
      cap -= take;
      if (h.rem <= 0) q.shift();
    }
    out.push({ date: d, rows: rows, used: S.minutes - cap });
    if (!q.length && !rows.length) break;
  }
  return out;
}
function dayLabel(d) {
  var t = today();
  return d === t ? "Today" : d === addDays(t, 1) ? "Tomorrow" : fmtDate(d);
}
var KIND = {
  review: "Review",
  start: "Start",
  continue: "Continue",
  finish: "Finish",
  lesson: "",
  quiz: "Quiz",
  exam: "Exam",
};
function schedEditor() {
  var days = DAYS_ORDER.map(function (d) {
    return (
      '<button data-act="day" data-day="' +
      d +
      '" aria-pressed="' +
      (S.days.includes(d) ? "true" : "false") +
      '">' +
      DAYS_SHORT[d] +
      "</button>"
    );
  }).join("");
  var st = stats(),
    perWeek = S.days.length * S.minutes,
    weeks = perWeek ? Math.ceil((st.totalMin - st.doneMin) / perWeek) : 0,
    first = firstStudyDate();
  var cal;
  if (!first) cal = '<p class="note">Pick at least one study day to create a calendar reminder.</p>';
  else if (DL)
    cal =
      '<div class="row"><button class="btn" data-act="ics">Add to my calendar (.ics)</button><button class="btn" data-act="json">Back up progress (.json)</button></div>';
  else
    cal =
      '<p class="note">Copy this into a file named rust-study.ics and import it into your calendar.</p><textarea readonly id="ics-text" style="min-height:110px;font-family:var(--font-mono);font-size:.76rem">' +
      esc(icsText()) +
      '</textarea><div class="row"><button class="btn small" data-act="copyics">Copy text</button></div>';
  return (
    '<div class="sched-ed"><div class="field"><span class="lbl">Study days</span><div class="days">' +
    days +
    "</div></div>" +
    '<div class="row"><div class="field"><label for="set-time">Start time</label><input type="time" id="set-time" value="' +
    esc(S.time) +
    '"></div>' +
    '<div class="field"><label for="set-min">Minutes per session</label><input type="number" id="set-min" min="15" max="480" step="15" value="' +
    S.minutes +
    '"></div>' +
    '<div class="field"><label for="set-start">Plan starts</label><input type="date" id="set-start" value="' +
    esc(S.startDate) +
    '"></div></div>' +
    '<p class="note">' +
    (perWeek
      ? Math.round(perWeek / 6) / 10 + " h per week, about " + weeks + " weeks to finish your study path."
      : "No study days selected.") +
    "</p>" +
    '<div class="field"><span class="lbl">Calendar reminder</span><p class="note" style="margin:0">A repeating event on your study days with an alert 10 minutes before. If you change the schedule, delete the old event before importing again.</p></div>' +
    cal +
    "</div>"
  );
}
function planPanel() {
  var sessions = S.days.length ? planSessions(5) : [];
  var daysTxt = DAYS_ORDER.filter(function (d) {
    return S.days.includes(d);
  })
    .map(function (d) {
      return DAYS_SHORT[d];
    })
    .join(", ");
  var list;
  if (!S.days.length) list = '<p class="muted">Choose your study days to get a plan.</p>';
  else if (!sessions.length || !sessions[0].rows.length)
    list = '<p class="muted">Nothing left to plan on your study path.</p>';
  else
    list =
      '<ol class="plan">' +
      sessions
        .filter(function (x) {
          return x.rows.length;
        })
        .map(function (x) {
          return (
            '<li><div class="ph"><b>' +
            esc(dayLabel(x.date)) +
            "</b><span>" +
            esc(S.time) +
            " &middot; " +
            x.used +
            " of " +
            S.minutes +
            " min</span></div><ul>" +
            x.rows
              .map(function (r) {
                if (r.quiz)
                  return (
                    '<li><button data-act="openquiz" data-id="' +
                    r.quiz.id +
                    '"><span class="pk quiz">Quiz</span><span class="pt"><span class="iid">' +
                    esc(r.quiz.n) +
                    "</span> " +
                    esc(r.quiz.t) +
                    ' quiz</span><span></span><span class="pm">' +
                    r.min +
                    " min</span></button></li>"
                  );
                if (r.exam)
                  return (
                    '<li><button data-act="exam" data-id="' +
                    r.exam.code +
                    '" data-v="' +
                    r.which +
                    '"><span class="pk exam">Exam</span><span class="pt"><span class="iid">' +
                    r.exam.code +
                    "</span> " +
                    (r.which === "mid" ? "Midterm" : "Final exam") +
                    '</span><span></span><span class="pm">' +
                    r.min +
                    " min</span></button></li>"
                  );
                return (
                  '<li><button data-act="open" data-id="' +
                  esc(r.it.id) +
                  '">' +
                  (KIND[r.kind] ? '<span class="pk ' + r.kind + '">' + KIND[r.kind] + "</span>" : "") +
                  '<span class="pt"><span class="iid">' +
                  esc(r.it.id) +
                  "</span> " +
                  esc(r.it.t) +
                  "</span>" +
                  lvDots(r.it.lv, false) +
                  '<span class="pm">' +
                  r.min +
                  " min</span></button></li>"
                );
              })
              .join("") +
            "</ul></li>"
          );
        })
        .join("") +
      "</ol>";
  return (
    '<section class="panel" id="plan"><div class="plan-h"><div><h2>Your next sessions</h2><p class="note">' +
    (S.days.length
      ? esc(daysTxt) +
        " at " +
        esc(S.time) +
        ", " +
        S.minutes +
        " min each. Reviews come first, then the next lessons on your path."
      : "No study days set.") +
    "</p></div>" +
    '<button class="btn small" data-act="sched" aria-expanded="' +
    schedOpen +
    '">' +
    (schedOpen ? "Done" : "Edit schedule") +
    "</button></div>" +
    (schedOpen ? schedEditor() : "") +
    list +
    "</section>"
  );
}

/* ================= Python runner (Pyodide in a worker) ================= */
var PY = { w: null, ready: null, seq: 0, pending: {}, failed: false, status: "" };
/* RUNTIME:BEGIN */
function pyInPage() {
  var base = new URL("pyodide/", document.baseURI).href;
  return Promise.all([import(base + "pyodide.mjs"), graderSrc()]).then(function (r) {
    return r[0]
      .loadPyodide({ indexURL: base, stdLibURL: base + "python_stdlib.zip.wasm" })
      .then(function (py) {
        return fetch(base + "tzdata.whl.wasm")
          .then(function (z) {
            return z.ok ? z.arrayBuffer() : null;
          })
          .then(
            function (buf) {
              if (buf)
                py.unpackArchive(buf, "zip", {
                  extractDir: py.runPython("import site; site.getsitepackages()[0]"),
                });
            },
            function () {},
          )
          .then(function () {
            py.runPython(r[1]);
            var fw = {
              inPage: true,
              onmessage: null,
              terminate: function () {},
              postMessage: function (m) {
                setTimeout(function () {
                  var out;
                  try {
                    var fn = py.globals.get(m.type);
                    out = {
                      id: m.id,
                      result:
                        m.type === "run"
                          ? fn(m.code, m.stdin || "")
                          : m.type === "grade"
                            ? fn(m.code, m.spec)
                            : fn(m.code),
                    };
                  } catch (e) {
                    out = { id: m.id, error: String((e && e.message) || e) };
                  }
                  if (fw.onmessage) fw.onmessage({ data: out });
                }, 0);
              },
            };
            return fw;
          });
      });
  });
}
function pyStart() {
  if (PY.ready) return PY.ready;
  if (PY.pageFw) {
    PY.w = PY.pageFw;
    PY.ready = Promise.resolve(PY.pageFw);
    return PY.ready;
  } // keep the in-page runtime once loaded
  PY.ready = new Promise(function (res, rej) {
    var settled = false;
    function viaPage(why) {
      if (settled) return;
      settled = true;
      try {
        PY.w && PY.w.terminate();
      } catch (e) {}
      PY.status = "in-page";
      if (typeof console !== "undefined")
        console.warn("Python worker unavailable (" + why + "); running Python in the page instead.");
      pyInPage().then(
        function (fw) {
          PY.w = fw;
          PY.pageFw = fw;
          fw.onmessage = function (ev) {
            var m = ev.data || {},
              p = PY.pending[m.id];
            if (p) {
              delete PY.pending[m.id];
              clearTimeout(p.t);
              p.res(m);
            }
          };
          toast(
            "Python is running inside the page because this browser blocked the background runner. It works, but long programs make the page wait.",
          );
          res(fw);
        },
        function (e) {
          PY.failed = true;
          rej(e);
        },
      );
    }
    var w;
    try {
      w = new Worker("py-worker.js", { type: "module" });
    } catch (e) {
      viaPage(String((e && e.message) || e));
      return;
    }
    PY.w = w;
    var guard = setTimeout(function () {
      PY.failed = true;
      rej(new Error("Python took too long to load"));
    }, 120000);
    w.onmessage = function (ev) {
      var m = ev.data || {};
      if (m.type === "ready") {
        clearTimeout(guard);
        if (!settled) {
          settled = true;
          PY.status = "worker";
          res(w);
        }
        return;
      }
      if (m.type === "fail") {
        clearTimeout(guard);
        viaPage(m.error || "failed");
        return;
      }
      var p = PY.pending[m.id];
      if (p) {
        delete PY.pending[m.id];
        clearTimeout(p.t);
        p.res(m);
      }
    };
    w.onerror = function (e) {
      clearTimeout(guard);
      if (!settled) viaPage((e && e.message) || "worker error");
    };
    /* RUNTIME:END */
  });
  return PY.ready;
}
function pyReset() {
  try {
    PY.w && PY.w.terminate();
  } catch (e) {}
  PY.w = null;
  PY.ready = null;
  PY.failed = false;
}
function pyCall(msg, ms) {
  return pyStart().then(function (w) {
    return new Promise(function (res) {
      var id = ++PY.seq;
      var t = setTimeout(function () {
        delete PY.pending[id];
        pyReset();
        res({ id: id, timeout: true });
      }, ms);
      PY.pending[id] = { res: res, t: t };
      w.postMessage(Object.assign({ id: id }, msg));
    });
  });
}

/* ================= code drafts ================= */
var CODEKEY = "rscc.code",
  CODE = {},
  codeDb = null,
  codeUid = null;
try {
  CODE = cleanCode(JSON.parse(localStorage.getItem(CODEKEY) || "{}"));
} catch (e) {
  CODE = {};
}
var codeTimers = {};
function codeSave(eid, val) {
  CODE[eid] = val;
  try {
    localStorage.setItem(CODEKEY, JSON.stringify(CODE));
  } catch (e) {}
  if (codeDb && codeUid) {
    clearTimeout(codeTimers[eid]);
    codeTimers[eid] = setTimeout(function () {
      codeDb
        .collection("data/users/" + codeUid)
        .doc("code_" + eid)
        .set({ c: val, ts: Date.now() })
        .catch(function () {});
    }, 1500);
  }
}
function codeLoadRemote(eid, ta) {
  if (!codeDb || !codeUid || CODE[eid] != null) return;
  codeDb
    .collection("data/users/" + codeUid)
    .doc("code_" + eid)
    .get()
    .then(function (s) {
      var d = s.exists ? s.data() : null;
      if (d && S.codeResetAt && (d.ts || 0) < S.codeResetAt) return; // from before a reset
      if (d && CODE[eid] == null) {
        CODE[eid] = d.c || "";
        if (ta && !ta.dataset.touched) {
          ta.value = CODE[eid];
          paintEditor(ta);
        }
      }
    })
    .catch(function () {});
}

/* ================= Claude as TA ================= */
var SAMPLE = null,
  taChats = {};
function taAvailable() {
  return !!SAMPLE && !S.taOff;
}
function taErr(e) {
  var c = e && e.code;
  if (
    c === "not_granted" ||
    c === "sampling_disabled" ||
    c === "not_declared" ||
    c === "capability_disabled" ||
    c === "capability_removed"
  ) {
    S.taOff = 1;
    save();
    return "The TA isn't available in this view, so TA features are now hidden.";
  }
  if (c === "rate_limited") return "Too many requests right now. Try again in a minute.";
  if (c === "session_expired") return "Sign in again to use the TA.";
  if (c === "invalid_json") return "The TA's answer couldn't be read. Try again.";
  if (c === "cancelled") return "";
  if (c === "local")
    return (
      "The local TA (" + TA_LOCAL + ") couldn't answer: " + (e.message || "") + ". Is Ollama still running?"
    );
  return "The TA couldn't answer just now. Try again.";
}
function exInfo(eid) {
  for (var i = 0; i < ITEMS.length; i++) {
    var it = ITEMS[i];
    for (var k = 0; k < it.ex.length; k++)
      if (it.ex[k].id === eid) return { it: it, e: it.ex[k], c: exC(it.id, eid) };
  }
  return null;
}
var GRADE = (window.PYCC_CONTENT || {}).grade || {};
function taReviewPrompt(info, code, tests) {
  var lvl = LEVELS[info.it.lv];
  return (
    "You are a supportive but rigorous teaching assistant for a university-style Rust course. Grade a student's exercise submission.\n\n" +
    "Course level of this lesson: " +
    info.it.lv +
    "/5 (" +
    lvl +
    "). Lesson: " +
    info.it.id +
    " " +
    info.it.t +
    " - " +
    info.it.learn +
    "\n" +
    "Exercise: " +
    info.e.t +
    " - " +
    info.e.p +
    "\n\n" +
    "Reference solution (for your calibration only; never paste it or large parts of it):\n" +
    (info.c && info.c.solution ? info.c.solution.slice(0, 6000) : "(none)") +
    "\n\n" +
    "Automated test results: " +
    (tests || "not run") +
    "\n\n" +
    "Student submission:\n<<<\n" +
    code.slice(0, 12000) +
    "\n>>>\n\n" +
    "Grade against this rubric, each 0-5: correctness (does it do what the exercise asks), readability (names, structure, comments appropriate to the level), robustness (edge cases, input handling), idiomatic (idiomatic Rust for the level, such as borrowing instead of cloning and Result instead of panics; do not penalise a beginner for not using features not yet taught). " +
    "Score is 0-100, weighting correctness most. If the submission is empty or unrelated, score 0.\n" +
    'Reply with only a JSON object: {"score": 0-100, "rubric": {"correctness": 0-5, "readability": 0-5, "robustness": 0-5, "idiomatic": 0-5}, "summary": "one sentence", "strengths": ["..."], "improvements": ["specific, actionable, max 3"], "next_step": "one concrete thing to try"}'
  );
}
function taAskPrompt(it, history) {
  var c = lessonC(it.id),
    ex = c && c.example ? c.example.code.slice(0, 2500) : "";
  var rules =
    "You are the teaching assistant for lesson " +
    it.id +
    ' "' +
    it.t +
    '" of a university-style Rust course (' +
    trackName(it.mod.track) +
    ", module " +
    it.mod.n +
    " " +
    it.mod.t +
    ", difficulty " +
    it.lv +
    "/5).\n" +
    "Lesson summary: " +
    it.learn +
    "\nExercises: " +
    it.ex
      .map(function (e) {
        return e.t + ": " + e.p;
      })
      .join(" | ") +
    "\nWorked example from the lesson:\n" +
    ex +
    "\n\n" +
    "Answer the student's questions about this lesson clearly and briefly, at their level. Prefer explanations, small examples and hints over complete exercise solutions; give a full solution only if the student explicitly asks for it after trying. Use plain text with short code blocks.";
  return [{ role: "user", content: rules }].concat(history);
}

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
  return M.find(function (m) {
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
  var g = S.auto && S.auto[e.id],
    ta = S.ta && S.ta[e.id],
    s = 0;
  if (S.ex[e.id]) s = S.peek[e.id] ? 70 : 100;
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
      return S.done[i.id];
    });
  var comps;
  if (c.studio) {
    var comp = its.length
      ? (its.filter(function (i) {
          return S.done[i.id];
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
      return S.quiz && S.quiz[m];
    });
    var qAvg = qm.length
      ? qm.reduce(function (a, m) {
          return a + (S.quiz && S.quiz[m] ? S.quiz[m].best : 0);
        }, 0) / qm.length
      : 0;
    var mid = S.exam && S.exam[c.code + "-mid"],
      fin = S.exam && S.exam[c.code + "-final"];
    var qSo = qTaken.length
      ? qTaken.reduce(function (a, m) {
          return a + S.quiz[m].best;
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
      { k: "Midterm", w: 20, v: mid ? mid.best : 0, vs: mid ? mid.best : 0, has: !!mid },
      { k: "Final", w: 30, v: fin ? fin.best : 0, vs: fin ? fin.best : 0, has: !!fin },
    ];
  }
  var any = comps.some(function (x) {
    return x.has;
  });
  var complete = c.studio
    ? its.every(function (i) {
        return S.done[i.id];
      })
    : comps.every(function (x) {
        return x.has;
      }) &&
      its.every(function (i) {
        return S.done[i.id];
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
    }, 0) / 100;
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
      el.textContent = m + ":" + pad(s);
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
  S.exam = S.exam || {};
  var prev = S.exam[k];
  var secs = null;
  if (EXAM.def.cert) {
    secs = {};
    EXAM.qs.forEach(function (q, i) {
      var s = secs[q.section] || (secs[q.section] = { r: 0, t: 0 });
      s.t++;
      if (r.per[i]) s.r++;
    });
  }
  S.exam[k] = {
    best: Math.max(r.pct, prev ? prev.best : 0),
    last: r.pct,
    n: (prev ? prev.n : 0) + 1,
    at: today(),
    secs: secs || (prev && prev.secs) || null,
  };
  bump(1);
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
  var rec = S.quiz && S.quiz[m.id];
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
    code = ta ? ta.value : CODE[eid] || "";
  var r = (RUNOUT[eid] = RUNOUT[eid] || {}),
    spec = GRADE[eid];
  codeSave(eid, code);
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
      logAttempt(eid, r.tests);
      S.auto = S.auto || {};
      var prev = S.auto[eid];
      S.auto[eid] = { p: Math.max(pass, prev ? prev.p : 0), t: r.tests.length, at: today() };
      if (pass === r.tests.length) {
        if (!S.ex[eid]) {
          S.ex[eid] = today();
          bump(1);
        }
        toast("All tests passed. Exercise ticked off.");
        if (REVIEW[eid])
          setTimeout(function () {
            finishReview(eid);
          }, 50);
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
    allok = pass === r.tests.length;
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
      : "<p><b>" + pass + " of " + r.tests.length + " tests passed</b></p>") +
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
  var c = exC(i.id, e.id) || {},
    lang = c.lang || "rust",
    isRs = lang === "rust",
    g = GRADE[e.id];
  if (!isRs && !taAvailable()) return "";
  var r = RUNOUT[e.id] || {},
    val = CODE[e.id] != null ? CODE[e.id] : g && g.starter ? g.starter : "";
  var ph = isRs
    ? "Paste your finished code from your IDE here, or write it here and test it in the Playground. Submit it to the TA for a grade."
    : "Paste your work here (commands, Cargo.toml, a written answer) for TA feedback.";
  var out =
    '<div class="ed" data-ed="' +
    e.id +
    '"><div class="ed-h"><span class="lbl">' +
    (isRs ? "Your code" : "Your work") +
    "</span>" +
    (g
      ? '<span class="note">' +
        (g.mutation ? "You write the tests" : "Autograded: " + g.cases.length + " tests") +
        "</span>"
      : "") +
    (S.ta && S.ta[e.id] ? '<span class="note">TA score: ' + S.ta[e.id].score + "</span>" : "") +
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
  var canGrade = g && RSG.ok;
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
        '" title="Compile with your Rust and run the tests (Ctrl+Shift+Enter)"' +
        (r.busy ? " disabled" : "") +
        ">Run tests</button>"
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
        ? "Run tests compiles your code with " +
          esc(RSG.version || "your Rust") +
          " on this computer and runs " +
          (g.mutation ? "your tests against the real code and each planted bug" : "the hidden tests") +
          "; Clippy adds style notes."
        : "Tests run automatically in the app on your computer when Rust is installed. Here, Test in Playground opens your code with the tests attached: choose <b>Test</b> next to Run, then tick the exercise when they pass. In your IDE, paste the tests under your code and run cargo test.") +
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
                return "<li>" + md(l.slice(2)) + "</li>";
              })
              .join("") +
            "</ul>"
          );
        var m = /^([A-Z][A-Za-z ]{2,40}): (.*)$/.exec(ls.join(" "));
        if (m && !head) return "<p><b>" + esc(m[1]) + ":</b> " + md(m[2]) + "</p>";
        return head + (ls.length ? "<p>" + md(ls.join(" ")) + "</p>" : "");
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
    var m = M.find(function (x) {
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
    await consoleRun(eid, ta ? ta.value : CODE[eid] || "");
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
    code = ta ? ta.value : CODE[eid] || "";
  var r = (RUNOUT[eid] = RUNOUT[eid] || {});
  codeSave(eid, code);
  r.busy = PY.w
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
        logAttempt(eid, r.tests);
        if (spec.partial) {
          toast(
            pass === r.tests.length
              ? "Basic checks passed. Finish with the checklist."
              : pass + " of " + r.tests.length + " basic checks passed.",
          );
          save();
        } else {
          S.auto = S.auto || {};
          var prev = S.auto[eid];
          S.auto[eid] = { p: Math.max(pass, prev ? prev.p : 0), t: r.tests.length, at: today() };
          if (pass === r.tests.length) {
            if (!S.ex[eid]) {
              S.ex[eid] = today();
              bump(1);
            }
            toast("All tests passed. Exercise ticked off.");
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
    PY.failed = true;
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
    code = (ta ? ta.value : CODE[eid] || "").trim();
  if (!code) {
    toast("Write or paste your answer first.");
    return;
  }
  codeSave(eid, code);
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
    S.ta = S.ta || {};
    var prev = S.ta[eid];
    S.ta[eid] = { score: Math.max(sc, prev ? prev.score : 0), last: sc, at: today() };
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

/* ================= Grades view ================= */
function testView() {
  var d = EXAM.def,
    done = EXAM.done,
    st = { ans: EXAM.ans, done: done, result: EXAM.result };
  var head =
    '<div class="exam-h"><div><p class="eyebrow">' +
    (d.cert ? "Certification practice" : "Course exam") +
    "</p><h1>" +
    esc(d.title) +
    '</h1><p class="note">' +
    EXAM.qs.length +
    " questions · " +
    d.minutes +
    " minutes · pass mark " +
    d.pass +
    "%" +
    (d.covers ? " · covers " + esc(d.covers) : "") +
    "</p></div>" +
    (done ? "" : '<div class="timer" id="exam-timer">' + d.minutes + ":00</div>") +
    "</div>";
  var res = "";
  if (done) {
    var r = EXAM.result,
      passed = r.pct >= d.pass;
    res =
      '<section class="panel exam-res ' +
      (passed ? "pass" : "fail") +
      '"><h2>' +
      r.pct +
      "% · " +
      (passed ? "Pass" : "Below the pass mark") +
      "</h2><p>" +
      r.right +
      " of " +
      r.total +
      " correct. Review the answers below, then go back to your grades.</p>";
    if (d.cert) {
      var c = CERT[d.cert],
        secs = {};
      EXAM.qs.forEach(function (q, i) {
        var s = secs[q.section] || (secs[q.section] = { r: 0, t: 0 });
        s.t++;
        if (r.per[i]) s.r++;
      });
      res +=
        '<ul class="secs">' +
        (c.sections || [])
          .map(function (s) {
            var x = secs[s.id] || { r: 0, t: 0 };
            return "<li><span>" + esc(s.id + ". " + s.title) + "</span><b>" + x.r + "/" + x.t + "</b></li>";
          })
          .join("") +
        "</ul>";
    }
    res +=
      '<div class="row"><button class="btn primary" data-act="examclose">Back to grades</button></div></section>';
  }
  var body =
    '<ol class="qlist">' +
    EXAM.qs
      .map(function (q, i) {
        return qBlock(q, i, st, "exam");
      })
      .join("") +
    "</ol>";
  var foot = done
    ? ""
    : '<div class="row exam-foot"><button class="btn primary" data-act="examsubmit">Submit exam</button><button class="btn" data-act="examquit">Leave without submitting</button><span class="note" id="exam-count">' +
      Object.keys(EXAM.ans).length +
      " of " +
      EXAM.qs.length +
      " answered</span></div>";
  return head + res + body + foot;
}
function viewGrades() {
  if (EXAM) return testView();
  var g = gpa();
  var years = [1, 2, 3]
    .map(function (y) {
      var cs = COURSES.filter(function (c) {
        return c.y === y;
      });
      var rows = cs
        .map(function (c) {
          var cg = courseGrade(c),
            mods = c.mods
              .map(function (m) {
                var x = modById(m);
                return x ? x.n : m;
              })
              .join(", ");
          var gradeCell = cg.complete
            ? '<b class="gl">' + cg.letter[0] + '</b><span class="note">' + cg.pct + "%</span>"
            : cg.any
              ? '<span class="ip">In progress</span><span class="note">' + cg.pct + "% on work so far</span>"
              : '<span class="note">Not started</span>';
          var comps = cg.comps
            .map(function (x) {
              return (
                '<span class="cp' +
                (x.has ? " has" : "") +
                '">' +
                x.k +
                " " +
                x.w +
                "%" +
                (x.has ? ": " + Math.round(cg.complete ? x.v : x.vs) + "%" : "") +
                (x.note && x.has ? " (" + x.note + " done)" : "") +
                "</span>"
              );
            })
            .join("");
          var exams = "";
          if (!c.studio) {
            ["mid", "final"].forEach(function (w) {
              var d = examDef(c, w),
                rec = S.exam && S.exam[d.key];
              exams +=
                '<button class="btn small" data-act="exam" data-id="' +
                c.code +
                '" data-v="' +
                w +
                '"' +
                (d.pool.length ? "" : " disabled") +
                ">" +
                (w === "mid" ? "Midterm" : "Final") +
                (rec ? " · " + rec.best + "%" : "") +
                "</button>";
            });
          }
          return (
            '<li class="course"><div class="c-h"><div><span class="ccode">' +
            c.code +
            "</span> <b>" +
            esc(c.t) +
            '</b><span class="note"> · ' +
            c.credits +
            " credits · modules " +
            esc(mods) +
            (c.studio ? " · studio" : "") +
            '</span></div><div class="gc">' +
            gradeCell +
            "</div></div>" +
            '<div class="comps">' +
            comps +
            "</div>" +
            (exams ? '<div class="row">' + exams + "</div>" : "") +
            "</li>"
          );
        })
        .join("");
      return (
        '<section class="panel year"><div class="y-h"><h2>' +
        YEARS[y] +
        '</h2></div><ul class="courses">' +
        rows +
        "</ul></section>"
      );
    })
    .join("");
  return (
    '<div class="intro"><div><h1>Grades</h1><p class="muted">Your course grades, quizzes and exams. Grades update as you complete exercises, quizzes and exams.</p></div></div>' +
    '<dl class="stats"><div><dt>GPA</dt><dd>' +
    (g.gpa != null ? g.gpa.toFixed(2) + " / 4.0" : "—") +
    "</dd></div><div><dt>Credits earned</dt><dd>" +
    g.earned +
    " / " +
    g.total +
    "</dd></div><div><dt>Courses completed</dt><dd>" +
    COURSES.filter(function (c) {
      return courseGrade(c).complete;
    }).length +
    " / " +
    COURSES.length +
    "</dd></div></dl>" +
    '<p class="note" style="margin:-8px 0 16px">Lecture courses: exercises 30%, chapter quizzes 20%, midterm 20%, final 30%. Studio courses: project work 70% (tests and TA reviews), completion 30%. Letter grades on a 4.0 scale; 60% passes. Exercises score 100 when solved unaided, 70 when you used the solution, or your TA score if higher.</p>' +
    years +
    '<p class="note" style="margin-top:16px">Grades here track your own progress. Rust has no widely recognised certification, so employers judge Rust skills by your code: the Track 3 projects and the minigrep and web server repositories are what to show.</p>' +
    '<section class="panel" style="margin-top:20px"><h2>Back up your progress</h2><p class="note" style="margin:6px 0 10px">Save a copy of your progress and code drafts as a file, or load one back in. Use it to move between the online page and the app on your computer.</p><div class="row"><button class="btn primary small" data-act="export">Export progress</button><button class="btn small" data-act="zipcode">Download my answers (.zip)</button><label class="btn small" style="display:inline-flex;align-items:center">Import progress<input type="file" id="imp" accept=".json,application/json" hidden></label></div><div id="importbox" class="resetbox" hidden><p class="imp-what"></p><div class="row"><button class="btn small" data-act="export">Download a backup first</button><button class="btn small resetgo" data-act="importgo">Replace my progress</button><button class="btn small" data-act="importcancel">Cancel</button></div></div></section>' +
    '<section class="panel" id="resetp" style="margin-top:20px"><h2>Start over</h2><p class="note" style="margin:6px 0 10px">Erase your progress and begin again at the first lesson. Your study schedule and display settings stay.</p><div class="row"><button class="btn small" data-act="resetask">Reset progress</button></div><div id="resetbox" class="resetbox" hidden><p><strong>This erases everything you have done in this course:</strong> lessons marked done, exercise results, notes, code drafts and the review schedule, on this device and wherever it is saved (your account online, or my-progress.json in the offline app). It can\'t be undone, except from a backup.</p><div class="row"><button class="btn small" data-act="export">Download a backup first</button><button class="btn small resetgo" data-act="resetgo">Erase my progress</button><button class="btn small" data-act="resetcancel">Cancel</button></div></div></section>'
  );
}

/* ---------- render + events ---------- */
function currentView() {
  var h = location.hash.replace("#", "");
  if (h === "reminders") {
    schedOpen = true;
    return "control";
  }
  return h === "curriculum" || h === "grades" || h === "map" ? h : "control";
}
/* MAP:BEGIN */
var PZ_ICON = {
  book: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linejoin="round"><path d="M3 5c3-1 6-1 9 1 3-2 6-2 9-1v14c-3-1-6-1-9 1-3-2-6-2-9-1z"/><path d="M12 6v14"/></svg>',
  pen: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M4 20l4-1 11-11-3-3L5 16z"/><path d="M14 6l3 3"/></svg>',
  layers:
    '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linejoin="round"><path d="M12 3l9 5-9 5-9-5z"/><path d="M3 13l9 5 9-5"/></svg>',
  redo: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M20 12a8 8 0 1 1-2.3-5.7"/><path d="M20 4v5h-5"/></svg>',
  route:
    '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="6" cy="19" r="2"/><circle cx="18" cy="5" r="2"/><path d="M8 19h7a3.5 3.5 0 0 0 0-7H9a3.5 3.5 0 0 1 0-7h7"/></svg>',
  check:
    '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="3" stroke-linecap="round" stroke-linejoin="round"><path d="M5 12l5 5 9-10"/></svg>',
  half: '<svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="8" fill="none" stroke="currentColor" stroke-width="2.5"/><path d="M12 4a8 8 0 0 1 0 16z" fill="currentColor"/></svg>',
  ring: '<svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="8" fill="none" stroke="currentColor" stroke-width="2.5"/></svg>',
};
var PZ_RINGS = ["#6366F1", "#0EA5E9", "#F59E0B", "#EC4899", "#10B981", "#8B5CF6"];
function pzStats(mods) {
  var r = { all: [], done: 0, exT: 0, exD: 0, modsDone: 0, due: 0 },
    t = today();
  mods.forEach(function (m) {
    var md = 0;
    m.items.forEach(function (i) {
      r.all.push(i);
      if (S.done[i.id]) {
        r.done++;
        md++;
        if (S.rev[i.id] && S.rev[i.id].due <= t) r.due++;
      }
      (i.ex || []).forEach(function (e) {
        r.exT++;
        if (S.ex[e.id]) r.exD++;
      });
    });
    if (md === m.items.length && md) r.modsDone++;
  });
  return r;
}
function pzLeaf(i, next) {
  var done = !!S.done[i.id],
    rv = S.rev[i.id],
    due = done && !!(rv && rv.due <= today());
  var exs = i.ex || [],
    exd = exs.filter(function (e) {
      return S.ex[e.id];
    }).length;
  var cls =
    "pz-leaf" +
    (done ? " done" : "") +
    (due ? " rev" : "") +
    (next ? " next" : "") +
    (i.kind === "project" ? " proj" : "");
  var tip =
    i.id +
    " " +
    i.t +
    (done ? " (complete" + (due ? ", review due" : "") + ")" : next ? " next up" : "") +
    (exs.length ? ". Exercises " + exd + " of " + exs.length : "");
  return (
    '<button type="button" class="' +
    cls +
    '" data-act="open" data-id="' +
    esc(i.id) +
    '" data-st="' +
    (done ? "done" : next ? "next" : "") +
    '" title="' +
    esc(tip) +
    '" aria-label="' +
    esc(tip) +
    '">' +
    '<span class="mk" aria-hidden="true"></span><span class="bx"><span class="id">' +
    esc(i.id) +
    '</span> <span class="tt">' +
    esc(i.t) +
    "</span>" +
    (exs.length
      ? '<span class="ex" aria-hidden="true">' +
        exs
          .map(function (e) {
            return "<i" + (S.ex[e.id] ? ' class="on"' : "") + "></i>";
          })
          .join("") +
        "</span>"
      : "") +
    (next ? ' <span class="tag">Next</span>' : "") +
    "</span></button>"
  );
}
function pzWeek() {
  var t = today(),
    dt = parse(t),
    dow = (dt.getDay() + 6) % 7,
    mon = addDays(t, -dow),
    goal = S.wgoal || Math.max(3, (S.days || []).length || 5);
  var done = Object.keys(S.done).filter(function (k) {
    return S.done[k] >= mon && S.done[k] <= t;
  }).length;
  var p = Math.min(100, Math.round((done / goal) * 100)),
    r = 50,
    c = 2 * Math.PI * r;
  var days = ["M", "T", "W", "T", "F", "S", "S"]
    .map(function (L, k) {
      var d = addDays(mon, k);
      return (
        '<span><i class="' +
        ((S.log[d] || 0) > 0 ? "on" : "") +
        (d === t ? " today" : "") +
        '" title="' +
        d +
        ": " +
        (S.log[d] || 0) +
        ' activity"></i>' +
        L +
        "</span>"
      );
    })
    .join("");
  var left = Math.max(0, goal - done),
    msg =
      done >= goal
        ? "Goal reached. Anything more is a bonus."
        : left === 1
          ? "One more lesson to reach this week's goal."
          : left + " more lessons to reach this week's goal.";
  return (
    '<div class="pz-goal"><div class="pz-gring"><svg viewBox="0 0 116 116" aria-hidden="true"><defs><linearGradient id="pzgoal" x1="0" y1="0" x2="1" y2="1"><stop offset="0" style="stop-color:#10B981"/><stop offset="1" style="stop-color:#0EA5E9"/></linearGradient></defs><circle class="bg" cx="58" cy="58" r="' +
    r +
    '" fill="none" stroke-width="12"/><circle class="fg" cx="58" cy="58" r="' +
    r +
    '" fill="none" stroke-width="12" stroke-linecap="round" stroke-dasharray="' +
    c.toFixed(1) +
    '" stroke-dashoffset="' +
    (c * (1 - p / 100)).toFixed(1) +
    '"/></svg>' +
    '<div class="c" role="img" aria-label="' +
    done +
    " of " +
    goal +
    ' lessons this week"><b>' +
    done +
    "/" +
    goal +
    "</b><span>this week</span></div></div>" +
    "<div><h3>Weekly goal</h3><p>" +
    msg +
    '</p><div class="pz-step" role="group" aria-label="Weekly goal"><button type="button" data-act="wgoal" data-v="-1" aria-label="Lower the goal">−</button><span>' +
    goal +
    ' lessons / week</span><button type="button" data-act="wgoal" data-v="1" aria-label="Raise the goal">+</button></div>' +
    '<div class="pz-days" aria-label="Days active this week">' +
    days +
    "</div></div></div>"
  );
}
function pzHeat() {
  var t = today(),
    dt = parse(t),
    dow = (dt.getDay() + 6) % 7,
    weeks = 26,
    start = addDays(t, -dow - 7 * (weeks - 1));
  var cells = "",
    months = "",
    lastM = -1,
    lastW = -9,
    active = 0,
    best = 0;
  for (var w = 0; w < weeks; w++) {
    var wk = addDays(start, 7 * w),
      m = parse(wk).getMonth();
    var lab = m !== lastM && w < weeks - 1 && w - lastW >= 3 && !(w === 0 && parse(wk).getDate() > 21);
    if (lab) lastW = w;
    months += "<span>" + (lab ? parse(wk).toLocaleDateString(undefined, { month: "short" }) : "") + "</span>";
    lastM = m;
    for (var d = 0; d < 7; d++) {
      var day = addDays(wk, d),
        n = S.log[day] || 0;
      if (day > t) {
        cells += '<i class="fut"></i>';
        continue;
      }
      if (n > 0) active++;
      best = Math.max(best, n);
      var lv = n === 0 ? "" : n <= 1 ? "l1" : n <= 3 ? "l2" : n <= 6 ? "l3" : "l4";
      cells +=
        '<i class="' +
        lv +
        (day === t ? " now" : "") +
        '" title="' +
        day +
        ": " +
        n +
        (n === 1 ? " item" : " items") +
        '"></i>';
    }
  }
  var stk = typeof calcStreak === "function" ? calcStreak() : 0;
  return (
    '<div class="pz-heat"><div class="dl" aria-hidden="true"><span>Mon</span><span></span><span>Wed</span><span></span><span>Fri</span><span></span><span></span></div>' +
    '<div class="pz-hw"><div class="ml" aria-hidden="true">' +
    months +
    '</div><div class="cells" role="img" aria-label="Activity over the last 26 weeks: ' +
    active +
    ' active days">' +
    cells +
    "</div></div></div>" +
    '<div class="pz-hstats"><span><b>' +
    stk +
    "</b> day streak</span><span><b>" +
    active +
    "</b> active days</span><span><b>" +
    best +
    "</b> best day</span>" +
    '<span class="pz-hleg" aria-hidden="true">Less<i></i><i style="background:color-mix(in srgb,var(--g1,#2563EB) 30%,var(--pz-card))"></i><i style="background:color-mix(in srgb,var(--g1,#2563EB) 55%,var(--pz-card))"></i><i style="background:color-mix(in srgb,var(--g2,#7C3AED) 75%,var(--pz-card))"></i><i style="background:var(--g2,#7C3AED)"></i>More</span></div>'
  );
}
function pzProgress(mods, st, pct, started, trackNext) {
  var ids = st.all.map(function (i) {
      return i.id;
    }),
    dates = ids
      .map(function (id) {
        return S.done[id];
      })
      .filter(Boolean);
  var now = new Date(),
    day = function (n) {
      var d = new Date(now);
      d.setDate(d.getDate() - n);
      return iso(d);
    };
  var weeks = 8,
    pts = [];
  for (var w = weeks; w >= 0; w--) {
    var cut = day(w * 7);
    pts.push(
      dates.filter(function (d) {
        return d <= cut;
      }).length,
    );
  }
  var week = dates.filter(function (d) {
    return d > day(7);
  }).length;
  var W = 320,
    H = 120,
    pad = 8,
    maxv = Math.max(4, Math.max.apply(null, pts)),
    n = pts.length;
  var xy = pts.map(function (v, k) {
    return [pad + (k * (W - 2 * pad)) / (n - 1), H - pad - (v / maxv) * (H - 2 * pad - 10)];
  });
  var path = "M" + xy[0][0].toFixed(1) + " " + xy[0][1].toFixed(1);
  for (var k = 1; k < n; k++) {
    var p0 = xy[k - 2] || xy[k - 1],
      p1 = xy[k - 1],
      p2 = xy[k],
      p3 = xy[k + 1] || p2;
    var c1x = p1[0] + (p2[0] - p0[0]) / 6,
      c1y = p1[1] + (p2[1] - p0[1]) / 6,
      c2x = p2[0] - (p3[0] - p1[0]) / 6,
      c2y = p2[1] - (p3[1] - p1[1]) / 6;
    c1y = Math.min(H - pad, c1y);
    c2y = Math.min(H - pad, c2y);
    path +=
      " C" +
      c1x.toFixed(1) +
      " " +
      c1y.toFixed(1) +
      " " +
      c2x.toFixed(1) +
      " " +
      c2y.toFixed(1) +
      " " +
      p2[0].toFixed(1) +
      " " +
      p2[1].toFixed(1);
  }
  var area =
    path +
    " L" +
    xy[n - 1][0].toFixed(1) +
    " " +
    (H - pad) +
    " L" +
    xy[0][0].toFixed(1) +
    " " +
    (H - pad) +
    " Z";
  var grid = [0.33, 0.66, 1]
    .map(function (f) {
      var y = (H - pad - f * (H - 2 * pad - 10)).toFixed(1);
      return '<line class="grid" x1="' + pad + '" x2="' + (W - pad) + '" y1="' + y + '" y2="' + y + '"/>';
    })
    .join("");
  var label = function (nd) {
    var d = new Date(now);
    d.setDate(d.getDate() - nd);
    return d.toLocaleDateString(undefined, { month: "short", day: "numeric" });
  };
  var svg =
    '<svg viewBox="0 0 ' +
    W +
    " " +
    H +
    '" preserveAspectRatio="none" role="img" aria-label="Lessons completed over the last 8 weeks: ' +
    pts.join(", ") +
    '"><defs>' +
    '<linearGradient id="pzarea" x1="0" y1="0" x2="0" y2="1"><stop offset="0" style="stop-color:var(--g2,#6366F1);stop-opacity:.35"/><stop offset="1" style="stop-color:var(--g2,#6366F1);stop-opacity:0"/></linearGradient>' +
    '<linearGradient id="pzline" x1="0" y1="0" x2="1" y2="0"><stop offset="0" style="stop-color:var(--g1,#2563EB)"/><stop offset="1" style="stop-color:var(--g2,#7C3AED)"/></linearGradient></defs>' +
    grid +
    '<path class="area" d="' +
    area +
    '"/><path class="line" d="' +
    path +
    '" vector-effect="non-scaling-stroke"/>' +
    "</svg>" +
    xy
      .map(function (p, k) {
        return (
          '<i class="pt' +
          (k === n - 1 ? " last" : "") +
          '" style="left:' +
          ((p[0] / W) * 100).toFixed(2) +
          "%;top:" +
          ((p[1] / H) * 100).toFixed(2) +
          '%" title="' +
          (k === n - 1 ? "Today" : label((n - 1 - k) * 7)) +
          ": " +
          pts[k] +
          ' lessons"></i>'
        );
      })
      .join("");
  var meter = mods
    .map(function (m) {
      var mn = m.items.length,
        d = m.items.filter(function (i) {
          return S.done[i.id];
        }).length,
        cur = trackNext && m.items.indexOf(trackNext) >= 0;
      return (
        '<button type="button" style="flex-grow:' +
        mn +
        ";--p:" +
        (mn ? Math.round((d / mn) * 100) : 0) +
        '%"' +
        (cur ? ' class="cur"' : "") +
        ' data-act="mapjump" data-v="' +
        m.id +
        '" title="' +
        esc(m.n + " " + m.t + ": " + d + " of " + mn + " lessons") +
        '" aria-label="' +
        esc(m.n + " " + m.t + ": " + d + " of " + mn + " lessons") +
        '"><i></i></button>'
      );
    })
    .join("");
  return (
    '<div class="pz-prog"><div class="pz-kpi"><div class="big"><b>' +
    pct +
    "%</b><span>complete</span>" +
    '<span class="pz-delta' +
    (week ? "" : " flat") +
    '">' +
    (week ? "↑ +" + week + " this week" : "No lessons this week") +
    "</span></div>" +
    '<div class="of"><b>' +
    st.done +
    "</b> of " +
    st.all.length +
    " lessons</div></div>" +
    '<div class="pz-chart"><div class="plot">' +
    svg +
    "</div>" +
    (dates.length
      ? ""
      : '<div class="empty">Your progress curve starts with your first finished lesson.</div>') +
    '<div class="xl"><span>' +
    label(weeks * 7) +
    "</span><span>" +
    label((weeks * 7) / 2) +
    "</span><span>Today</span></div></div>" +
    '<div class="pz-meter" role="group" aria-label="Modules">' +
    meter +
    "</div>" +
    '<div class="pz-chips"><span><i style="background:var(--pz-green)"></i><b>' +
    st.modsDone +
    '</b> complete</span><span><i style="background:var(--pz-sky)"></i><b>' +
    started +
    '</b> in progress</span><span><i style="background:var(--pz-line)"></i><b>' +
    (mods.length - st.modsDone - started) +
    '</b> not started</span><span style="margin-left:auto">One bar per module</span></div></div>'
  );
}
function viewMap() {
  var tr = S.mapTrack || S.track || "F",
    mods = M.filter(function (m) {
      return m.track === tr;
    });
  var st = pzStats(mods),
    pct = st.all.length ? Math.round((st.done / st.all.length) * 100) : 0;
  var nx = nextItem(),
    trackNext = st.all.find(function (i) {
      return !S.done[i.id];
    });
  var name = (document.querySelector(".bname") || {}).textContent || "Course";
  var started = mods.filter(function (m) {
    var d = m.items.filter(function (i) {
      return S.done[i.id];
    }).length;
    return d && d < m.items.length;
  }).length;
  var fact = function (ic, b, s) {
    return (
      '<div class="pz-fact"><span class="pz-ico" aria-hidden="true">' +
      PZ_ICON[ic] +
      "</span><div><b>" +
      b +
      "</b> <span>" +
      s +
      "</span></div></div>"
    );
  };
  var tracks = ["F", "A", "P"]
    .filter(function (k) {
      return M.some(function (m) {
        return m.track === k;
      });
    })
    .map(function (k) {
      var its = [];
      M.forEach(function (m) {
        if (m.track === k) its = its.concat(m.items);
      });
      var d = its.filter(function (i) {
        return S.done[i.id];
      }).length;
      return (
        '<button type="button" data-act="maptrack" data-v="' +
        k +
        '" aria-pressed="' +
        (tr === k) +
        '">' +
        esc(trackName(k).replace(/^Track \d+ · /, "")) +
        " <small>" +
        (its.length ? Math.round((d / its.length) * 100) : 0) +
        "%</small></button>"
      );
    })
    .join("");
  var h =
    '<div class="pz">' +
    '<div class="pz-head"><div><h1 class="pz-title">' +
    esc(name) +
    '</h1><div class="pz-sub">' +
    esc(trackName(tr)) +
    "</div></div>" +
    '<div class="pz-facts">' +
    fact("book", st.done + "/" + st.all.length, "lessons complete") +
    fact("pen", st.exD + "/" + st.exT, "exercises done") +
    fact("layers", st.modsDone + "/" + mods.length, "modules complete") +
    fact("redo", st.due, st.due === 1 ? "review due today" : "reviews due today") +
    "</div></div>" +
    '<div class="pz-tracks" role="group" aria-label="Track"><span class="pz-ico" aria-hidden="true">' +
    PZ_ICON.route +
    '</span><b style="margin-right:4px">Tracks:</b>' +
    tracks +
    "</div>" +
    '<div class="pz-grid2"><section class="pz-sec"><div class="pz-tab"><h2 class="pz-th">You are here</h2></div><div class="pz-here">' +
    '<div class="pz-ring"><div>' +
    (trackNext ? esc(trackNext.id) + "<small>next lesson</small>" : "Done!<small>track complete</small>") +
    "</div></div>" +
    "<div>" +
    (trackNext
      ? "<h3>Up next</h3><p>" +
        esc(trackNext.t) +
        '</p><button type="button" class="pz-btn" data-act="open" data-id="' +
        esc(trackNext.id) +
        '">Open the lesson →</button>'
      : "<h3>Track complete</h3><p>Every lesson in this track is done. Pick another track above.</p>") +
    '<h3 style="margin-top:16px">Reviews</h3><p>' +
    (st.due
      ? st.due + " lesson" + (st.due > 1 ? "s" : "") + " due for review today: they're marked yellow below."
      : "Nothing due today. Finished lessons come back for review on a schedule.") +
    "</p></div>" +
    "</div></section>" +
    '<section class="pz-sec"><div class="pz-tab"><h2 class="pz-th">Progress</h2></div>' +
    pzProgress(mods, st, pct, started, trackNext) +
    "</section></div>" +
    '<div class="pz-grid2"><section class="pz-sec"><div class="pz-tab"><h2 class="pz-th">This week</h2></div>' +
    pzWeek() +
    '</section><section class="pz-sec"><div class="pz-tab"><h2 class="pz-th">Activity</h2></div>' +
    pzHeat() +
    "</section></div>" +
    '<section class="pz-sec"><div class="pz-tab"><h2 class="pz-th">Modules</h2></div><div class="pz-badges">' +
    mods
      .map(function (m, k) {
        var n = m.items.length,
          d = m.items.filter(function (i) {
            return S.done[i.id];
          }).length,
          p = n ? Math.round((d / n) * 100) : 0;
        var cur = trackNext && m.items.indexOf(trackNext) >= 0;
        return (
          '<button type="button" class="pz-badge' +
          (d === n && n ? " done" : "") +
          (cur ? " cur" : "") +
          '" data-act="mapjump" data-v="' +
          m.id +
          '" style="--c:' +
          PZ_RINGS[k % PZ_RINGS.length] +
          ";--p:" +
          p +
          '%" title="' +
          esc(m.n + " " + m.t + ": " + d + " of " + n + " lessons") +
          '"><span class="rg"><span><b>' +
          esc(m.n) +
          "</b><small>" +
          d +
          "/" +
          n +
          '</small></span></span><span class="cap">' +
          esc(m.t) +
          "</span></button>"
        );
      })
      .join("") +
    "</div></section>" +
    '<section class="pz-sec" style="margin-bottom:0"><div class="pz-tab"><h2 class="pz-th">Roadmap</h2></div>' +
    '<div class="pz-legend"><span><i style="background:var(--pz-green)"></i>Complete</span><span><i style="background:var(--pz-org)"></i>Next lesson</span><span><i style="background:var(--pz-yel)"></i>Review due</span><span><i style="background:transparent;box-shadow:inset 0 0 0 2px var(--pz-sub)"></i>Not started</span></div>' +
    '<div class="pz-road"><svg class="pz-lines" aria-hidden="true"></svg><div class="pz-cap"><b>' +
    pct +
    "%</b><small>" +
    esc(trackName(tr).split(" · ")[0]) +
    "</small></div>";
  mods.forEach(function (m, k) {
    var n = m.items.length,
      d = m.items.filter(function (i) {
        return S.done[i.id];
      }).length,
      p = n ? Math.round((d / n) * 100) : 0;
    var first =
      m.items.find(function (i) {
        return !S.done[i.id];
      }) || m.items[0];
    var cur = trackNext && m.items.indexOf(trackNext) >= 0;
    var half = Math.ceil(n / 2),
      L = m.items.slice(0, half),
      R = m.items.slice(half);
    var side = function (list, c) {
      return list.length
        ? '<div class="pz-side ' +
            c +
            '">' +
            list
              .map(function (i) {
                return pzLeaf(i, nx && nx.id === i.id);
              })
              .join("") +
            "</div>"
        : "";
    };
    var s = d === n && n ? "done" : d ? "part" : "todo";
    h +=
      '<div class="pz-row" id="map-' +
      m.id +
      '" data-st="' +
      s +
      '">' +
      side(L, "l") +
      '<button type="button" class="pz-node ' +
      s +
      (cur ? " cur" : "") +
      '" style="--c:' +
      PZ_RINGS[k % PZ_RINGS.length] +
      '" data-act="open" data-id="' +
      esc(first.id) +
      '" title="' +
      esc(m.n + " " + m.t + ": " + d + " of " + n + " lessons complete") +
      '">' +
      '<span class="dot">' +
      esc(m.n) +
      '</span><span style="min-width:0;flex:1"><span class="nt">' +
      esc(m.t) +
      '</span><span class="nc">' +
      (s === "done" ? "✓ Complete" : d + " of " + n + " lessons") +
      '</span><span class="nb"><i style="width:' +
      p +
      '%"></i></span></span></button>' +
      side(R, "r") +
      "</div>";
  });
  h +=
    '<div class="pz-cap end"><b>' +
    (st.done === st.all.length && st.all.length ? "★" : st.all.length - st.done) +
    "</b><small>" +
    (st.done === st.all.length && st.all.length ? "done" : "to go") +
    "</small></div></div></section></div>";
  return h;
}
function mapDraw() {
  var road = document.querySelector(".pz-road"),
    svg = road && road.querySelector(".pz-lines");
  if (!svg) return;
  var box = road.getBoundingClientRect(),
    W = box.width,
    H = road.scrollHeight;
  svg.setAttribute("viewBox", "0 0 " + W + " " + H);
  svg.setAttribute("width", W);
  svg.setAttribute("height", H);
  var rel = function (el) {
    var r = el.getBoundingClientRect();
    return {
      l: r.left - box.left,
      r: r.right - box.left,
      t: r.top - box.top,
      b: r.bottom - box.top,
      cx: (r.left + r.right) / 2 - box.left,
      cy: (r.top + r.bottom) / 2 - box.top,
    };
  };
  var narrow = W < 700,
    out = [];
  var cap = rel(road.querySelector(".pz-cap")),
    end = rel(road.querySelector(".pz-cap.end"));
  var spineX = narrow ? cap.cx : W / 2;
  road.querySelectorAll(".pz-row").forEach(function (row) {
    var node = row.querySelector(".pz-node");
    if (!node) return;
    var n = rel(node);
    row.querySelectorAll(".pz-leaf").forEach(function (leaf) {
      var f = rel(leaf),
        cls = "br" + (leaf.dataset.st ? " " + leaf.dataset.st : ""),
        d;
      var elbow = function (x1, y1, xm, y2, x2) {
        var dy = y2 - y1,
          r = Math.min(10, Math.abs(dy) / 2, Math.abs(xm - x1), Math.abs(x2 - xm));
        if (Math.abs(dy) < 1) return "M" + x1 + " " + y1 + " H" + x2;
        var sx = xm > x1 ? 1 : -1,
          sy = dy > 0 ? 1 : -1,
          ex = x2 > xm ? 1 : -1;
        return (
          "M" +
          x1 +
          " " +
          y1 +
          " H" +
          (xm - sx * r) +
          " Q" +
          xm +
          " " +
          y1 +
          " " +
          xm +
          " " +
          (y1 + sy * r) +
          " V" +
          (y2 - sy * r) +
          " Q" +
          xm +
          " " +
          y2 +
          " " +
          (xm + ex * r) +
          " " +
          y2 +
          " H" +
          x2
        );
      };
      if (narrow) {
        var x0 = n.l + 18,
          r0 = Math.min(10, Math.abs(f.cy - n.b));
        d =
          "M" +
          x0 +
          " " +
          n.b +
          " V" +
          (f.cy - r0) +
          " Q" +
          x0 +
          " " +
          f.cy +
          " " +
          (x0 + r0) +
          " " +
          f.cy +
          " H" +
          f.l;
      } else if (f.r <= n.l) {
        d = elbow(n.l, n.cy, (n.l + f.r) / 2, f.cy, f.r);
      } else {
        d = elbow(n.r, n.cy, (n.r + f.l) / 2, f.cy, f.l);
      }
      out.push('<path class="' + cls + '" d="' + d + '"/>');
    });
  });
  svg.innerHTML =
    '<defs><linearGradient id="pzspine" gradientUnits="userSpaceOnUse" x1="' +
    spineX +
    '" y1="' +
    cap.cy +
    '" x2="' +
    spineX +
    '" y2="' +
    end.cy +
    '"><stop offset="0" style="stop-color:var(--g1,#2563EB)"/><stop offset=".5" style="stop-color:var(--g2,#7C3AED)"/><stop offset="1" style="stop-color:#0EA5E9"/></linearGradient></defs><path class="sp" d="M' +
    spineX +
    " " +
    cap.cy +
    " V" +
    end.cy +
    '"/>' +
    out.join("");
}
var mapResizeT = 0;
window.addEventListener("resize", function () {
  clearTimeout(mapResizeT);
  mapResizeT = setTimeout(function () {
    if (currentView() === "map") mapDraw();
  }, 120);
});
if (document.fonts && document.fonts.ready)
  document.fonts.ready.then(function () {
    if (currentView() === "map") mapDraw();
  });
document.addEventListener("click", function (ev) {
  var g = ev.target.closest && ev.target.closest('[data-act="wgoal"]');
  if (g) {
    var cur = S.wgoal || Math.max(3, (S.days || []).length || 5);
    S.wgoal = Math.max(1, Math.min(30, cur + Number(g.dataset.v)));
    save();
    render();
    return;
  }
  var b = ev.target.closest && ev.target.closest('[data-act="maptrack"],[data-act="mapjump"]');
  if (!b) return;
  if (b.dataset.act === "maptrack") {
    S.mapTrack = b.dataset.v;
    save();
    render();
    window.scrollTo({ top: 0 });
    return;
  }
  var row = document.getElementById("map-" + b.dataset.v);
  if (row) row.scrollIntoView({ behavior: "smooth", block: "center" });
});
/* MAP:END */
function render() {
  var v = currentView(),
    el = document.getElementById("view");
  el.innerHTML =
    v === "curriculum"
      ? viewCurriculum()
      : v === "grades"
        ? viewGrades()
        : v === "map"
          ? viewMap()
          : viewControl();
  document.querySelectorAll("[data-tab]").forEach(function (a) {
    if (a.dataset.tab === v) a.setAttribute("aria-current", "page");
    else a.removeAttribute("aria-current");
  });
  highlight(el);
  if (v === "map") requestAnimationFrame(mapDraw);
}
function go(view) {
  if (location.hash === "#" + view) {
    render();
  } else {
    location.hash = "#" + view;
  }
}
function openItem(id) {
  var it = ITEMS.find(function (i) {
    return i.id === id;
  });
  if (!it) return;
  openItems.add(it.id);
  openItems.add(it.mod.id);
  S.track = it.mod.track;
  if (S.lvf && S.lvf !== it.lv) S.lvf = 0;
  go("curriculum");
  setTimeout(function () {
    var el = document.querySelector('[data-item="' + id + '"]');
    if (el) el.scrollIntoView({ block: "start" });
  }, 60);
}
function toggleEx(id) {
  if (S.ex[id]) {
    delete S.ex[id];
    bump(-1);
  } else {
    S.ex[id] = today();
    bump(1);
  }
  save();
  render();
  var el = document.querySelector('input[data-act="ex"][data-id="' + id + '"]');
  if (el) el.focus();
}
function completeItem(id) {
  var it = ITEMS.find(function (i) {
    return i.id === id;
  });
  if (!it) return;
  if (S.done[id]) {
    delete S.done[id];
    delete S.rev[id];
    bump(-1);
  } else {
    S.done[id] = today();
    bump(1);
    if (it.kind !== "project") {
      S.rev[id] = { stage: 0, due: addDays(today(), INTERVALS[0]) };
      toast("Lesson complete. First review is tomorrow.");
    } else {
      toast("Project complete.");
    }
    var nx = nextItem();
    if (nx) {
      openItems.delete(id);
      openItems.add(nx.id);
      openItems.add(nx.mod.id);
    }
  }
  save();
  render();
}
function reviewItem(id) {
  var r = S.rev[id];
  if (!r) return;
  r.stage++;
  if (r.stage >= INTERVALS.length) {
    delete S.rev[id];
    toast("Review finished. This lesson is locked in.");
  } else {
    r.due = addDays(today(), INTERVALS[r.stage]);
    toast("Next review in " + INTERVALS[r.stage] + " days.");
  }
  bump(1);
  save();
  render();
}
async function dl(name, text) {
  if (!DL) return;
  try {
    await DL.save({ filename: name, data: text });
    toast("Saved " + name);
  } catch (e) {
    if (e && e.code === "declined") return;
    toast("Could not save the file here.");
  }
}

document.addEventListener("click", function (e) {
  var b = e.target.closest("[data-act]");
  if (!b || b.tagName === "INPUT") return;
  var a = b.dataset.act,
    id = b.dataset.id;
  if (a === "open") openItem(id);
  else if (a === "complete") completeItem(id);
  else if (a === "review") reviewItem(id);
  else if (a === "reviews") {
    var r = document.getElementById("reviews");
    if (r) r.scrollIntoView({ block: "start" });
  } else if (a === "tab") go(b.dataset.view);
  else if (a === "sched") {
    schedOpen = !schedOpen;
    if (currentView() !== "control") go("control");
    else render();
    if (schedOpen)
      setTimeout(function () {
        var el = document.getElementById("plan");
        if (el) el.scrollIntoView({ block: "start" });
      }, 40);
  } else if (a === "openmod") {
    openItems.add(id);
    var om = M.find(function (m) {
      return m.id === id;
    });
    if (om) S.track = om.track;
    S.lvf = 0;
    go("curriculum");
    setTimeout(function () {
      var el = document.querySelector('[data-mod="' + id + '"]');
      if (el) el.scrollIntoView({ block: "start" });
    }, 60);
  } else if (a === "jump") {
    var nx = nextItem();
    if (nx) openItem(nx.id);
    else toast("Nothing left on your study path.");
  } else if (a === "track") {
    S.track = b.dataset.v;
    S.lvf = 0;
    save();
    render();
    window.scrollTo(0, 0);
  } else if (a === "lvf") {
    S.lvf = Number(b.dataset.v) || 0;
    save();
    render();
  } else if (a === "lvgo") {
    var lv = Number(b.dataset.v),
      nx2 = nextItem();
    var pref = nx2 ? nx2.mod.track : "F",
      order = [pref].concat(
        ["F", "A", "P"].filter(function (x) {
          return x !== pref;
        }),
      );
    var undone = function (tr) {
      return ITEMS.some(function (i) {
        return i.mod.track === tr && i.lv === lv && !S.done[i.id];
      });
    };
    var has = function (tr) {
      return ITEMS.some(function (i) {
        return i.mod.track === tr && i.lv === lv;
      });
    };
    S.track = order.find(undone) || order.find(has) || pref;
    S.lvf = lv;
    save();
    go("curriculum");
  } else if (a === "day") {
    var d = Number(b.dataset.day);
    if (S.days.includes(d))
      S.days = S.days.filter(function (x) {
        return x !== d;
      });
    else S.days = S.days.concat([d]);
    save();
    render();
  } else if (a === "run") doRun(id, "run");
  else if (a === "check") doRun(id, "check");
  else if (a === "tareview") doReview(id);
  else if (a === "ask") doAsk(id);
  else if (a === "askstop") {
    var chs = taChats[id];
    if (chs && chs.ctl) chs.ctl.abort();
  } else if (a === "quizopen") {
    QSTATE[id] = { ans: {}, done: false, open: true };
    refreshQuiz(id);
  } else if (a === "quizretake") {
    QSTATE[id] = { ans: {}, done: false, open: true };
    refreshQuiz(id);
  } else if (a === "quizsubmit") {
    var qs = (QUIZ[id] || []).filter(function (x) {
        return x.pool === "quiz";
      }),
      stq = QSTATE[id];
    if (stq) {
      stq.result = scoreQs(qs, stq.ans);
      stq.done = true;
      S.quiz = S.quiz || {};
      var pq = S.quiz[id];
      S.quiz[id] = {
        best: Math.max(stq.result.pct, pq ? pq.best : 0),
        last: stq.result.pct,
        n: (pq ? pq.n : 0) + 1,
        at: today(),
      };
      bump(1);
      save();
      refreshQuiz(id);
      toast("Quiz score: " + stq.result.pct + "%");
    }
  } else if (a === "openquiz") {
    var qm = modById(id);
    if (qm) {
      S.track = qm.track;
      S.lvf = 0;
      openItems.add(id);
      QSTATE[id] = QSTATE[id] || { ans: {}, done: false, open: true };
      QSTATE[id].open = true;
      save();
      go("curriculum");
      setTimeout(function () {
        var el = document.querySelector('[data-quiz="' + id + '"]');
        if (el) el.scrollIntoView({ block: "start" });
      }, 80);
    }
  } else if (a === "exam") {
    var cc = COURSES.find(function (c) {
      return c.code === id;
    });
    if (cc) startTest(examDef(cc, b.dataset.v));
  } else if (a === "certexam") startTest(certDef(id, Number(b.dataset.v)));
  else if (a === "examsubmit") submitTest(false);
  else if (a === "examquit") {
    clearInterval(examTick);
    EXAM = null;
    render();
  } else if (a === "examclose") {
    EXAM = null;
    render();
    window.scrollTo(0, 0);
  } else if (a === "conclear") {
    var rc = RUNOUT[id];
    if (rc) {
      rc.con = null;
      var ic = exInfo(id);
      if (ic) refreshItem(ic.it.id);
    }
  } else if (a === "importgo" || a === "importcancel") {
    var ib = document.getElementById("importbox");
    if (ib) ib.hidden = true;
    if (a === "importgo" && pendingImport) {
      applyBackup(pendingImport);
      toast("Progress imported");
    }
    pendingImport = null;
  } else if (a === "resetask" || a === "resetcancel") {
    var rb = document.getElementById("resetbox");
    if (rb) rb.hidden = a === "resetcancel";
  } else if (a === "resetgo") {
    resetProgress();
  } else if (a === "export") {
    if (DL)
      dl(
        "rust-course-progress-" + today() + ".json",
        JSON.stringify(
          { app: "rust-course", version: 1, exported: new Date().toISOString(), state: S, code: CODE },
          null,
          2,
        ),
      );
    else toast("Downloads aren't available in this view.");
  } else if (a === "skel") {
    var sk = S.skel || (S.skel = {});
    sk[id] = sk[id] == null ? 0 : sk[id] + 1;
    save();
    render();
  } else if (a === "hint") {
    S.hint[id] = (S.hint[id] || 0) + 1;
    save();
    render();
  } else if (a === "sol") {
    if (shownSol.has(id)) shownSol.delete(id);
    else {
      shownSol.add(id);
      if (!S.peek[id]) {
        S.peek[id] = today();
        save();
      }
    }
    render();
  } else if (a === "copy") {
    var txt = copyText(b.dataset.key);
    if (navigator.clipboard && navigator.clipboard.writeText) {
      navigator.clipboard.writeText(txt).then(
        function () {
          toast("Copied");
        },
        function () {
          selectCode(b);
        },
      );
    } else selectCode(b);
  } else if (a === "ics") dl("rust-study.ics", icsText());
  else if (a === "json") dl("rust-progress.json", JSON.stringify(S, null, 2));
  else if (a === "copyics") {
    var ta = document.getElementById("ics-text");
    if (navigator.clipboard && navigator.clipboard.writeText) {
      navigator.clipboard.writeText(ta.value).then(
        function () {
          toast("Copied");
        },
        function () {
          ta.select();
          toast("Select and copy the text");
        },
      );
    } else {
      ta.select();
      toast("Select and copy the text");
    }
  }
});
document.addEventListener("change", function (e) {
  if (e.target && e.target.id === "imp") {
    var f = e.target.files && e.target.files[0];
    if (!f) return;
    f.text()
      .then(askImport)
      .catch(function () {
        toast("That file couldn't be read.");
      });
    e.target.value = "";
    return;
  }
  var el = e.target;
  if (el.dataset && el.dataset.act === "ex") {
    toggleEx(el.dataset.id);
    return;
  }
  if (el.dataset && el.dataset.q) {
    var stt = el.dataset.q === "exam" ? EXAM : QSTATE[el.dataset.q.replace(/^quiz-/, "")];
    if (!stt || stt.done) return;
    var qi = Number(el.dataset.i),
      qj = Number(el.dataset.j);
    if (el.type === "radio") stt.ans[qi] = [qj];
    else {
      var cur = (stt.ans[qi] || []).filter(function (x) {
        return x !== qj;
      });
      if (el.checked) cur.push(qj);
      stt.ans[qi] = cur;
      if (!cur.length) delete stt.ans[qi];
    }
    var cnt = document.getElementById("exam-count");
    if (cnt && EXAM) cnt.textContent = Object.keys(EXAM.ans).length + " of " + EXAM.qs.length + " answered";
    return;
  }
  if (el.id === "set-time" && /^\d\d:\d\d$/.test(el.value)) {
    S.time = el.value;
    save();
    render();
  } else if (el.id === "set-min") {
    var n = Math.max(15, Math.min(480, Math.round(Number(el.value) || 90)));
    S.minutes = n;
    save();
    render();
  } else if (el.id === "set-start" && el.value) {
    S.startDate = el.value;
    save();
    render();
  } else if (el.id === "set-path") {
    S.path = el.value;
    var nx = nextItem();
    if (nx) S.track = nx.mod.track;
    save();
    render();
  }
});
var noteTimer = null;
document.addEventListener("input", function (e) {
  var el = e.target;
  if (e.target && e.target.dataset && e.target.dataset.code) {
    var pl = document.getElementById("pl-" + e.target.dataset.code);
    if (pl)
      pl.href = playUrl(
        GRADE[e.target.dataset.code] ? rsWithTests(e.target.dataset.code, e.target.value) : e.target.value,
      );
  }
  if (el.dataset && el.dataset.code) {
    el.dataset.touched = "1";
    var ce = el.dataset.code,
      cv = el.value;
    clearTimeout(codeTimers["l" + ce]);
    codeTimers["l" + ce] = setTimeout(function () {
      codeSave(ce, cv);
    }, 500);
    return;
  }
  if (el.dataset && el.dataset.stdin) {
    var rs = (RUNOUT[el.dataset.stdin] = RUNOUT[el.dataset.stdin] || {});
    rs.stdin = el.value;
    return;
  }
  if (el.dataset && el.dataset.note) {
    var id = el.dataset.note,
      val = el.value;
    clearTimeout(noteTimer);
    noteTimer = setTimeout(function () {
      if (val.trim()) S.notes[id] = val;
      else delete S.notes[id];
      save();
    }, 600);
  }
});
document.addEventListener(
  "toggle",
  function (e) {
    var d = e.target;
    if (!(d instanceof HTMLDetailsElement)) return;
    var id = d.dataset.item || d.dataset.mod;
    if (!id) return;
    if (d.open) {
      openItems.add(id);
      if (d.dataset.item) {
        var body = d.querySelector(".ibody");
        if (body && !body.firstChild) {
          var it = ITEMS.find(function (i) {
            return i.id === id;
          });
          if (it) {
            body.innerHTML = itemBody(it);
            it.ex.forEach(function (x) {
              codeLoadRemote(x.id, document.getElementById("ed-" + x.id));
            });
          }
        }
      }
      highlight(d);
    } else openItems.delete(id);
  },
  true,
);
function selectCode(b) {
  var pre = b.closest(".code").querySelector("pre");
  try {
    var r = document.createRange();
    r.selectNodeContents(pre);
    var s = window.getSelection();
    s.removeAllRanges();
    s.addRange(r);
    toast("Selected. Press Ctrl+C or Cmd+C to copy.");
  } catch (e) {
    toast("Select the code to copy it.");
  }
}
function refreshQuiz(mid) {
  var sec = document.querySelector('[data-quiz="' + mid + '"]'),
    m = modById(mid);
  if (sec && m) {
    var y = window.scrollY;
    var tmp = document.createElement("div");
    tmp.innerHTML = quizBlock(m);
    sec.replaceWith(tmp.firstChild);
    highlight(document.querySelector('[data-quiz="' + mid + '"]'));
    window.scrollTo(0, y);
  } else render();
}
document.addEventListener("keydown", function (e) {
  var el = e.target;
  if (!el || !el.dataset) return;
  if (el.dataset.code) {
    if (e.key === "Tab" && !e.shiftKey) {
      e.preventDefault();
      var s0 = el.selectionStart,
        s1 = el.selectionEnd;
      el.value = el.value.slice(0, s0) + "    " + el.value.slice(s1);
      el.selectionStart = el.selectionEnd = s0 + 4;
      el.dispatchEvent(new Event("input", { bubbles: true }));
    } else if (e.key === "Enter" && (e.ctrlKey || e.metaKey)) {
      e.preventDefault();
      if (e.shiftKey && GRADE[el.dataset.code] && RSG.ok) {
        doRun(el.dataset.code, "check");
      } else {
        var pl = document.getElementById("pl-" + el.dataset.code);
        if (pl) window.open(pl.href, "_blank", "noopener");
      }
    }
  } else if (el.dataset.ask && e.key === "Enter" && (e.ctrlKey || e.metaKey)) {
    e.preventDefault();
    doAsk(el.dataset.ask);
  }
});
window.addEventListener("hashchange", function () {
  render();
  window.scrollTo(0, 0);
});

/* ---------- backup + standalone mode ---------- */
var APP_ID = "rust-course";
function applyBackup(b) {
  if (!b || !b.state || typeof b.state !== "object") throw new Error("bad backup");
  S = cleanState(b.state);
  var code = cleanCode(b.code);
  Object.keys(code).forEach(function (k) {
    codeSave(k, code[k]);
  });
  save();
  render();
}
// A file picked with "Import progress": checked, then shown in #importbox until the learner confirms.
var pendingImport = null;
function askImport(text) {
  var b;
  try {
    b = JSON.parse(text);
  } catch (e) {
    b = null;
  }
  if (!b || !b.state || typeof b.state !== "object" || Array.isArray(b.state)) {
    toast("That file is not a progress backup.");
    return;
  }
  // Backups from before the "app" field was added have none: accept those.
  if (b.app != null && b.app !== APP_ID) {
    toast("That backup is from another course (" + String(b.app).slice(0, 40) + "), so it wasn't loaded.");
    return;
  }
  var incoming = cleanState(b.state);
  pendingImport = { app: APP_ID, state: incoming, code: cleanCode(b.code) };
  var box = document.getElementById("importbox");
  if (!box) return;
  var plural = function (n, word) {
    return n + " " + word + (n === 1 ? "" : "s");
  };
  var count = function (st) {
    return (
      plural(Object.keys(st.done || {}).length, "lesson") +
      " and " +
      plural(Object.keys(st.ex || {}).length, "exercise")
    );
  };
  var when =
    typeof b.exported === "string" && STATE_DATE.test(b.exported.slice(0, 10)) ? b.exported.slice(0, 10) : "";
  box.querySelector(".imp-what").textContent =
    "The file" +
    (when ? " from " + when : "") +
    " has " +
    count(incoming) +
    " done. " +
    "Loading it replaces your progress here (" +
    count(S) +
    " done).";
  box.hidden = false;
}
// Erase this course's progress everywhere it is kept, then reload so every view starts clean.
// Kept: the study schedule (days, time, minutes) and display settings (stored separately).
async function resetProgress() {
  var fresh = defaults();
  ["days", "time", "minutes"].forEach(function (k) {
    if (S[k] != null) fresh[k] = S[k];
  });
  // Code drafts saved to the account before this moment are ignored from now on (see codeLoadRemote).
  fresh.codeResetAt = Date.now();
  S = fresh;
  CODE = {};
  REVIEW = {};
  try {
    localStorage.setItem(KEY, JSON.stringify(S));
    localStorage.removeItem(CODEKEY);
    localStorage.removeItem("rscc.review");
  } catch (e) {}
  toast("Erasing your progress...");
  // Wait for the saved copies to be overwritten before reloading, or the old progress would come back.
  try {
    if (typeof DISK !== "undefined" && DISK)
      await fetch("api/progress", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: diskBody(),
      });
    if (ref) await push();
  } catch (e) {}
  location.reload();
}
var browserDL = {
  save: async function (o) {
    var a = document.createElement("a");
    a.href = URL.createObjectURL(new Blob([o.data], { type: "application/octet-stream" }));
    a.download = o.filename;
    document.body.appendChild(a);
    a.click();
    setTimeout(function () {
      URL.revokeObjectURL(a.href);
      a.remove();
    }, 1000);
  },
};
/* DISK:BEGIN */
var DISK = false,
  diskTimer = 0;
async function diskInit() {
  if (!/^(127\.0\.0\.1|localhost)$/.test(location.hostname)) return false;
  var j;
  try {
    var r = await fetch("api/progress", { cache: "no-store" });
    if (!r.ok) return false;
    j = await r.json();
  } catch (e) {
    return false;
  }
  DISK = true;
  diskStatus(true);
  var d = j && j.data,
    dts = (d && d.state && d.state.ts) || 0;
  if (dts > (S.ts || 0)) {
    applyBackup(d);
    toast("Loaded your progress from this computer");
  } else if (S.ts) diskPush();
  return dts > 0 || !!S.ts;
}
function diskBody() {
  return JSON.stringify({
    app: "rust-course",
    version: 1,
    exported: new Date().toISOString(),
    state: S,
    code: CODE,
  });
}
// The header says whether the last save reached my-progress.json. When it didn't (the course was
// stopped, the disk is full, the folder is read-only), the progress is still in this browser.
function diskStatus(ok) {
  var el = document.getElementById("sync");
  if (el) el.setAttribute("data-s", ok ? "local" : "error");
  var t = document.getElementById("sync-t");
  if (t)
    t.textContent = ok ? "Saved on this computer" : "Couldn't save to this computer, kept in this browser";
}
function diskPush(leaving) {
  clearTimeout(diskTimer);
  var b = diskBody();
  try {
    fetch("api/progress", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: b,
      keepalive: !!leaving && b.length < 60000,
    }).then(
      function (r) {
        diskStatus(r.ok);
      },
      function () {
        if (!leaving) diskStatus(false);
      },
    );
  } catch (e) {
    diskStatus(false);
  }
}
function diskSoon() {
  clearTimeout(diskTimer);
  diskTimer = setTimeout(diskPush, 800);
}
window.addEventListener("pagehide", function () {
  if (DISK) diskPush(true);
});
/* DISK:END */
/* TALOCAL:BEGIN */
var TA_LOCAL = "";
function taMsgs(input) {
  return typeof input === "string" ? [{ role: "user", content: input }] : input;
}
async function taLocalCall(input, json, signal) {
  var r = await fetch("api/ta", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ messages: taMsgs(input), json: !!json }),
    signal: signal,
  });
  var j = {};
  try {
    j = await r.json();
  } catch (e) {}
  if (!r.ok) throw { code: "local", message: j.error || "HTTP " + r.status };
  return j.text || "";
}
async function taLocalInit() {
  if (SAMPLE || !/^(127\.0\.0\.1|localhost)$/.test(location.hostname)) return;
  var st;
  try {
    var r = await fetch("api/ta", { cache: "no-store" });
    if (!r.ok) return;
    st = await r.json();
  } catch (e) {
    return;
  }
  if (!st || !st.ok) return;
  TA_LOCAL = st.model || "a local model";
  var f = async function (input, opts) {
    opts = opts || {};
    var text;
    try {
      text = await taLocalCall(input, false, opts.signal);
    } catch (e) {
      if (e && e.name === "AbortError") throw { code: "cancelled" };
      throw e;
    }
    if (opts.onText)
      try {
        opts.onText({ text: text, delta: text });
      } catch (e) {}
    return { text: text, truncated: false };
  };
  f.json = async function (input, opts) {
    var text = await taLocalCall(input, true, opts && opts.signal);
    var m = /\{[\s\S]*\}|\[[\s\S]*\]/.exec(text);
    try {
      return JSON.parse(m ? m[0] : text);
    } catch (e) {
      throw { code: "invalid_json" };
    }
  };
  SAMPLE = f;
  S.taOff = 0;
  if (typeof render === "function")
    try {
      render();
    } catch (e) {}
}
/* TALOCAL:END */
async function initStandalone() {
  DL = browserDL;
  setSync("local");
  taLocalInit();
  if (await diskInit()) return;
  if (S.ts) return;
  try {
    var r = await fetch("progress.json", { cache: "no-store" });
    if (r.ok) {
      applyBackup(await r.json());
      toast("Loaded your saved progress");
    }
  } catch (e) {}
}

/* ---------- cloud sync (optional) ---------- */
function withTimeout(p, ms) {
  return Promise.race([
    p,
    new Promise(function (_, rej) {
      setTimeout(function () {
        rej(new Error("timeout"));
      }, ms);
    }),
  ]);
}
async function initCloud() {
  if (!window.claude || !window.claude.use) return initStandalone();
  try {
    var caps = await Promise.all([
      window.claude.use("db"),
      window.claude.use("user"),
      window.claude.use("downloads"),
      window.claude.use("sample"),
    ]);
    DL = caps[2];
    SAMPLE = caps[3] || null;
    var id = caps[1] ? await caps[1].id() : null;
    if (!caps[0] || !id) {
      render();
      setSync("local");
      return;
    }
    codeDb = caps[0];
    codeUid = id;
    ref = caps[0].doc("data/users/" + id + "/rust1");
    var snap = await withTimeout(ref.get(), 10000);
    if (snap.exists) {
      var d = snap.data();
      if ((d.ts || 0) > S.ts) {
        S = cleanState(JSON.parse(JSON.stringify(d)));
        try {
          localStorage.setItem(KEY, JSON.stringify(S));
        } catch (e) {}
        setSync("cloud");
      } else if (S.ts > (d.ts || 0)) {
        await push();
      } else setSync("cloud");
    } else if (S.ts > 0) {
      await push();
    } else setSync("cloud");
    if (!S.migA) {
      try {
        var o1 = await withTimeout(caps[0].doc("data/users/" + id + "/rust0").get(), 10000);
        migrateV1(o1.exists ? o1.data() : {});
        save();
      } catch (e) {}
    }
    render();
  } catch (e) {
    setSync("error");
    render();
  }
}

/* ================= polish layer: editor, search, navigation ================= */
var NICE_LANG = {
  rust: "Rust",
  python: "Python",
  pycon: "Python shell",
  bash: "Terminal",
  shell: "Terminal",
  text: "Text",
  markdown: "Markdown",
  md: "Markdown",
  yaml: "YAML",
  toml: "TOML",
  ini: "Settings file",
  sql: "SQL",
  xml: "XML",
  html: "HTML",
  dockerfile: "Dockerfile",
  json: "JSON",
};
var IS_MAC = /Mac|iPhone|iPad/.test(navigator.platform || navigator.userAgent || "");
var MODK = IS_MAC ? "⌘" : "Ctrl";
document.querySelectorAll(".kmod").forEach(function (k) {
  k.textContent = MODK + " K";
});

function nextExId(eid) {
  var info = exInfo(eid);
  if (!info) return null;
  var k = info.it.ex.findIndex(function (x) {
    return x.id === eid;
  });
  var n = info.it.ex[k + 1];
  return n ? n.id : null;
}
function nextLessonBtn(i) {
  var k = ITEMS.indexOf(i),
    n = ITEMS[k + 1];
  if (!n || n.mod.track !== i.mod.track) return "";
  return (
    '<button class="btn nextl" data-act="open" data-id="' +
    esc(n.id) +
    '"><span>Next lesson</span><b>' +
    esc(n.id + " " + n.t) +
    "</b></button>"
  );
}

/* ---------- code editor: colours, line numbers, indentation ---------- */
function hlPython(code) {
  if (window.hljs) {
    try {
      return window.hljs.highlight(code, { language: "rust", ignoreIllegals: true }).value;
    } catch (e) {}
  }
  return esc(code);
}
function paintEditor(ta) {
  var w = ta && ta.closest(".cm");
  if (!w) return;
  var v = ta.value;
  w.querySelector(".cm-hl code").innerHTML = hlPython(v) + "\n ";
  var n = v.split("\n").length,
    g = w.querySelector(".cm-gut");
  if (g.childElementCount !== n) {
    var h = "";
    for (var k = 1; k <= n; k++) h += "<span>" + k + "</span>";
    g.innerHTML = h;
  }
}
var CHARW = 0;
function charWidth(ta) {
  if (CHARW) return CHARW;
  var sp = document.createElement("span");
  sp.textContent = "0000000000";
  sp.style.cssText = "position:absolute;visibility:hidden;white-space:pre;font:" + getComputedStyle(ta).font;
  document.body.appendChild(sp);
  CHARW = sp.getBoundingClientRect().width / 10 || 8;
  sp.remove();
  return CHARW;
}
function followCaret(ta) {
  var sc = ta.closest(".cm-scroll");
  if (!sc) return;
  var v = ta.value,
    p = ta.selectionEnd,
    col = p - (v.lastIndexOf("\n", p - 1) + 1),
    row = v.slice(0, p).split("\n").length - 1;
  var lh = parseFloat(getComputedStyle(ta).lineHeight) || 20,
    y = 10 + row * lh;
  if (y < sc.scrollTop) sc.scrollTop = Math.max(0, y - 10);
  else if (y + lh > sc.scrollTop + sc.clientHeight) sc.scrollTop = y + lh - sc.clientHeight + 12;
  if (sc.scrollWidth <= sc.clientWidth) return;
  var gw = (sc.querySelector(".cm-gut") || {}).offsetWidth || 0;
  var x = gw + 12 + col * charWidth(ta);
  if (x < sc.scrollLeft + gw + 12) sc.scrollLeft = Math.max(0, x - gw - 40);
  else if (x > sc.scrollLeft + sc.clientWidth - 24) sc.scrollLeft = x - sc.clientWidth + 48;
}
function enhanceEditors(root) {
  (root || document).querySelectorAll("textarea.code-ed:not([data-cm])").forEach(function (ta) {
    ta.setAttribute("data-cm", "1");
    var lang = ta.dataset.lang || "python";
    if (lang !== "rust") return;
    var w = document.createElement("div");
    w.className = "cm";
    w.innerHTML =
      '<div class="cm-scroll"><div class="cm-row"><div class="cm-gut" aria-hidden="true"></div><div class="cm-inner"><pre class="cm-hl" aria-hidden="true"><code></code></pre></div></div></div>';
    ta.parentNode.insertBefore(w, ta);
    w.querySelector(".cm-inner").appendChild(ta);
    ta.setAttribute("wrap", "off");
    ta.setAttribute("aria-label", "Code editor");
    paintEditor(ta);
    var eid = ta.dataset.code,
      spec = GRADE[eid],
      box = ta.closest(".ed");
    var tips = document.createElement("p");
    tips.className = "kbd-tips";
    tips.innerHTML =
      '<span class="fs">Text size <button type="button" data-act="edfs" data-v="-1" title="Smaller code text"><span aria-hidden="true">A\u2212</span><span class="sr-only">Smaller code text</span></button><button type="button" data-act="edfs" data-v="1" title="Larger code text"><span aria-hidden="true">A+</span><span class="sr-only">Larger code text</span></button></span><span><kbd>' +
      MODK +
      "</kbd>+<kbd>Enter</kbd> open in Playground</span>" +
      (spec ? "<span><kbd>" + MODK + "</kbd>+<kbd>Shift</kbd>+<kbd>Enter</kbd> run tests</span>" : "") +
      "<span><kbd>" +
      MODK +
      "</kbd>+<kbd>/</kbd> comment lines</span><span><kbd>Tab</kbd> / <kbd>Shift</kbd>+<kbd>Tab</kbd> indent</span>";
    w.insertAdjacentElement("afterend", tips);
    var head = box && box.querySelector(".ed-h");
    if (head) {
      var tools = document.createElement("span");
      tools.className = "edtools";
      tools.innerHTML =
        '<button type="button" class="linkbtn" data-act="copycode" data-id="' +
        eid +
        '">Copy</button>' +
        (spec && testsDownloadable(spec)
          ? '<button type="button" class="linkbtn" data-act="dltests" data-id="' +
            eid +
            '" title="Download this exercise with its tests to run on your computer">Download tests</button>'
          : "") +
        (canCompare(eid)
          ? '<button type="button" class="linkbtn" data-act="compare" data-id="' +
            eid +
            '" aria-expanded="' +
            !!COMPARE[eid] +
            '">' +
            (COMPARE[eid] ? "Hide comparison" : "Compare with model answer") +
            "</button>"
          : "");
      head.appendChild(tools);
    }
    markError(ta);
    if (COMPARE[eid] && canCompare(eid)) tips.insertAdjacentHTML("afterend", compareHtml(eid, ta.value));
    if (head && spec && spec.starter && !head.querySelector("[data-act=resetcode]")) {
      var rb = document.createElement("button");
      rb.type = "button";
      rb.className = "linkbtn resetcode";
      rb.dataset.act = "resetcode";
      rb.dataset.id = eid;
      rb.textContent = "Reset to starter code";
      tools.appendChild(rb);
    }
  });
}
var LASTRUN = {};
var _doRun = doRun;
var LASTMODE = {};
doRun = function (eid, mode) {
  var ta = document.getElementById("ed-" + eid);
  LASTRUN[eid] = ta ? ta.value : CODE[eid] || "";
  LASTMODE[eid] = mode;
  return _doRun(eid, mode);
};
var _highlight = highlight;
highlight = function (root) {
  _highlight(root);
  enhanceEditors(root || document);
};

function editText(ta, a, b, text) {
  ta.focus();
  ta.setSelectionRange(a, b);
  var ok;
  try {
    ok = text
      ? document.execCommand("insertText", false, text)
      : a === b
        ? true
        : document.execCommand("delete");
  } catch (e) {
    ok = false;
  }
  if (!ok) {
    ta.setRangeText(text, a, b, "end");
    ta.dispatchEvent(new Event("input", { bubbles: true }));
  }
}
document.addEventListener(
  "keydown",
  function (e) {
    var ta = e.target;
    if (!ta || !ta.closest || !ta.closest(".cm") || ta.tagName !== "TEXTAREA") return;
    var v = ta.value,
      s = ta.selectionStart,
      en = ta.selectionEnd;
    function ls(p) {
      return v.lastIndexOf("\n", p - 1) + 1;
    }
    function stop() {
      e.preventDefault();
      e.stopImmediatePropagation();
    }
    if (e.key === "Tab" && !e.ctrlKey && !e.metaKey && !e.altKey) {
      var a = ls(s),
        multi = v.slice(s, en).indexOf("\n") >= 0;
      if (!multi && !e.shiftKey) {
        stop();
        var col = s - a;
        editText(ta, s, en, "    ".slice(col % 4));
        return;
      }
      stop();
      var b = en;
      if (b > s && v[b - 1] === "\n") b--;
      var le = v.indexOf("\n", b);
      if (le < 0) le = v.length;
      var lines = v.slice(a, le).split("\n");
      var out = lines
        .map(function (l) {
          return e.shiftKey ? l.replace(/^ {1,4}/, "") : l.length ? "    " + l : l;
        })
        .join("\n");
      if (out === v.slice(a, le)) return;
      var firstShift = e.shiftKey
        ? -(lines[0].length - lines[0].replace(/^ {1,4}/, "").length)
        : lines[0].length
          ? 4
          : 0;
      editText(ta, a, le, out);
      if (multi) ta.setSelectionRange(a, a + out.length);
      else {
        var c = Math.max(a, s + firstShift);
        ta.setSelectionRange(c, c);
      }
    } else if (e.key === "Enter" && !e.ctrlKey && !e.metaKey && !e.shiftKey && !e.altKey && !e.isComposing) {
      var a2 = ls(s),
        line = v.slice(a2, s),
        ind = (line.match(/^ */) || [""])[0];
      if (/[{([]\s*(\/\/.*)?$/.test(line) && !/^\s*\/\//.test(line)) ind += "    ";
      stop();
      editText(ta, s, en, "\n" + ind);
    } else if (e.key === "}" && s === en && /^ {4,}$/.test(v.slice(ls(s), s))) {
      stop();
      editText(ta, s - 4, s, "}");
    } else if (e.key === "Backspace" && s === en && s > 0) {
      var a3 = ls(s),
        before = v.slice(a3, s);
      if (before.length && /^ +$/.test(before)) {
        var k = before.length % 4 || 4;
        stop();
        editText(ta, s - k, s, "");
      }
    } else if (e.key === "/" && (e.ctrlKey || e.metaKey)) {
      stop();
      var a4 = ls(s),
        b4 = en;
      if (b4 > s && v[b4 - 1] === "\n") b4--;
      var le4 = v.indexOf("\n", b4);
      if (le4 < 0) le4 = v.length;
      var ls4 = v.slice(a4, le4).split("\n");
      var on = ls4
        .filter(function (l) {
          return l.trim();
        })
        .every(function (l) {
          return /^\s*\/\//.test(l);
        });
      var ind4 = Math.min.apply(
        null,
        ls4
          .filter(function (l) {
            return l.trim();
          })
          .map(function (l) {
            return l.match(/^ */)[0].length;
          })
          .concat([999]),
      );
      var o4 = ls4
        .map(function (l) {
          if (!l.trim()) return l;
          return on ? l.replace(/^(\s*)\/\/ ?/, "$1") : l.slice(0, ind4) + "// " + l.slice(ind4);
        })
        .join("\n");
      editText(ta, a4, le4, o4);
      if (s !== en) ta.setSelectionRange(a4, a4 + o4.length);
    }
  },
  true,
);
document.addEventListener("input", function (e) {
  var ta = e.target;
  if (ta && ta.closest && ta.closest(".cm")) {
    paintEditor(ta);
    followCaret(ta);
    clearError(ta);
  }
});
["keyup", "click"].forEach(function (t) {
  document.addEventListener(t, function (e) {
    var ta = e.target;
    if (ta && ta.closest && ta.closest(".cm") && ta.tagName === "TEXTAREA") followCaret(ta);
  });
});

/* ---------- search ---------- */
var IDX = null,
  palSel = 0,
  palRows = [];
function buildIdx() {
  IDX = [];
  ITEMS.forEach(function (i) {
    var dp = DEEP[i.id];
    IDX.push({
      k: "Lesson",
      id: i.id,
      lid: i.id,
      t: i.t,
      sub: trackName(i.mod.track) + " · " + i.mod.n + " " + i.mod.t,
      tt: (i.id + " " + i.t).toLowerCase(),
      txt: (
        i.learn +
        " " +
        i.mod.t +
        (dp ? " " + dp.idea.join(" ") + " " + dp.keys.join(" ") : "")
      ).toLowerCase(),
    });
    i.ex.forEach(function (x) {
      IDX.push({
        k: "Exercise",
        id: x.id,
        lid: i.id,
        t: x.t,
        sub: i.id + " " + i.t,
        tt: (x.id + " " + x.t).toLowerCase(),
        txt: (x.p || "").toLowerCase(),
      });
    });
  });
}
function palHtml() {
  return '<div class="pal-box" role="dialog" aria-modal="true" aria-label="Search the course"><div class="pal-in"><svg viewBox="0 0 20 20" aria-hidden="true"><circle cx="8.5" cy="8.5" r="5.5" fill="none" stroke="currentColor" stroke-width="2"/><path d="M13 13l4 4" stroke="currentColor" stroke-width="2" stroke-linecap="round"/></svg><input id="pal-q" type="text" placeholder="Search lessons and exercises: try \'borrow\', \'trait\' or 4.2" autocomplete="off" spellcheck="false" aria-controls="pal-r"><button type="button" class="pal-x" data-act="palclose">Esc</button></div><ul id="pal-r" role="listbox" aria-label="Matching lessons and exercises"></ul><p class="pal-f"><span><kbd>↑</kbd><kbd>↓</kbd> move</span><span><kbd>Enter</kbd> open</span><span><kbd>Esc</kbd> close</span></p></div>';
}
function palSearch(q) {
  if (!IDX) buildIdx();
  q = q.trim().toLowerCase();
  if (!q) {
    var n = nextItem(),
      start = n ? ITEMS.indexOf(n) : 0;
    return ITEMS.slice(start, start + 6).map(function (i, k) {
      return {
        k: k ? "Coming up" : "Continue",
        id: i.id,
        lid: i.id,
        t: i.t,
        sub: trackName(i.mod.track) + " · " + i.mod.t,
      };
    });
  }
  var words = q.split(/\s+/);
  return IDX.map(function (r) {
    var sc = 0;
    for (var w = 0; w < words.length; w++) {
      var x = words[w],
        inT = r.tt.indexOf(x),
        inB = r.txt.indexOf(x);
      if (inT < 0 && inB < 0) return null;
      sc += inT === 0 ? 6 : inT > 0 ? 4 : 1;
    }
    if (r.id.toLowerCase() === q) sc += 20;
    if (r.k === "Lesson") sc += 0.5;
    return { r: r, sc: sc };
  })
    .filter(Boolean)
    .sort(function (a, b) {
      return b.sc - a.sc;
    })
    .slice(0, 40)
    .map(function (x) {
      return x.r;
    });
}
function palRender() {
  var q = document.getElementById("pal-q").value;
  palRows = palSearch(q);
  palSel = Math.min(palSel, Math.max(0, palRows.length - 1));
  var ul = document.getElementById("pal-r");
  ul.innerHTML = palRows.length
    ? palRows
        .map(function (r, k) {
          var done = r.k === "Exercise" ? !!S.ex[r.id] : !!S.done[r.id];
          return (
            '<li role="option" id="pal-o' +
            k +
            '" aria-selected="' +
            (k === palSel) +
            '" data-k="' +
            k +
            '"><span class="pk2">' +
            esc(r.k) +
            '</span><span class="pt2"><b>' +
            esc(r.id + " " + r.t) +
            "</b><small>" +
            esc(r.sub) +
            "</small></span>" +
            (done ? '<span class="pdone" title="Done">✓</span>' : "") +
            "</li>"
          );
        })
        .join("")
    : '<li class="pal-none">Nothing matches &ldquo;' + esc(q) + "&rdquo;. Try a shorter word.</li>";
  document
    .getElementById("pal-q")
    .setAttribute("aria-activedescendant", palRows.length ? "pal-o" + palSel : "");
  var cur = document.getElementById("pal-o" + palSel);
  if (cur) cur.scrollIntoView({ block: "nearest" });
}
function palOpen() {
  var p = document.getElementById("pal");
  if (!p) {
    p = document.createElement("div");
    p.id = "pal";
    p.className = "pal";
    p.innerHTML = palHtml();
    document.body.appendChild(p);
    p.addEventListener("mousedown", function (e) {
      if (e.target === p) palClose();
    });
    p.querySelector("#pal-q").addEventListener("input", function () {
      palSel = 0;
      palRender();
    });
    p.querySelector("#pal-r").addEventListener("click", function (e) {
      var li = e.target.closest("li[data-k]");
      if (li) {
        palSel = +li.dataset.k;
        palGo();
      }
    });
  }
  p.hidden = false;
  document.documentElement.classList.add("pal-on");
  palSel = 0;
  var q = p.querySelector("#pal-q");
  q.value = "";
  palRender();
  setTimeout(function () {
    q.focus();
  }, 0);
}
function palClose() {
  var p = document.getElementById("pal");
  if (p) p.hidden = true;
  document.documentElement.classList.remove("pal-on");
}
function palGo() {
  var r = palRows[palSel];
  if (!r) return;
  palClose();
  openItem(r.lid);
  if (r.id !== r.lid)
    setTimeout(function () {
      var el =
        document.querySelector('[data-ed="' + r.id + '"]') ||
        document.querySelector('input[data-act="ex"][data-id="' + r.id + '"]');
      var li = el && el.closest("li");
      if (li) {
        li.scrollIntoView({ block: "start" });
        li.classList.add("flash");
        setTimeout(function () {
          li.classList.remove("flash");
        }, 1600);
      }
    }, 160);
}
document.addEventListener("keydown", function (e) {
  var p = document.getElementById("pal"),
    on = p && !p.hidden;
  if ((e.key === "k" || e.key === "K") && (e.ctrlKey || e.metaKey)) {
    e.preventDefault();
    on ? palClose() : palOpen();
    return;
  }
  if (!on) {
    var t = e.target,
      typing =
        t &&
        (t.tagName === "INPUT" || t.tagName === "TEXTAREA" || t.tagName === "SELECT" || t.isContentEditable);
    if (e.key === "/" && !typing && !e.ctrlKey && !e.metaKey) {
      e.preventDefault();
      palOpen();
    }
    return;
  }
  if (e.key === "Escape") {
    e.preventDefault();
    palClose();
  } else if (e.key === "ArrowDown") {
    e.preventDefault();
    palSel = Math.min(palRows.length - 1, palSel + 1);
    palRender();
  } else if (e.key === "ArrowUp") {
    e.preventDefault();
    palSel = Math.max(0, palSel - 1);
    palRender();
  } else if (e.key === "Enter") {
    e.preventDefault();
    palGo();
  }
});

/* ---------- extra buttons ---------- */
document.addEventListener("click", function (e) {
  var b = e.target.closest("[data-act]");
  if (!b) return;
  var a = b.dataset.act,
    id = b.dataset.id;
  if (a === "search") palOpen();
  else if (a === "palclose") palClose();
  else if (a === "continue") {
    var n = nextItem();
    if (n) openItem(n.id);
    else go("curriculum");
  } else if (a === "resetcode") {
    if (!b.dataset.armed) {
      b.dataset.armed = "1";
      b.textContent = "Click again to replace your code";
      setTimeout(function () {
        if (b.isConnected) {
          delete b.dataset.armed;
          b.textContent = "Reset to starter code";
        }
      }, 3500);
      return;
    }
    var ta = document.getElementById("ed-" + id),
      sp = GRADE[id];
    if (!ta || !sp) return;
    editText(ta, 0, ta.value.length, sp.starter || "");
    codeSave(id, ta.value);
    delete b.dataset.armed;
    b.textContent = "Reset to starter code";
    toast("Starter code restored. Press " + MODK + "+Z to undo.");
  } else if (a === "nextex") {
    var nx = nextExId(id),
      info = exInfo(id);
    var target = nx ? document.querySelector('[data-ed="' + nx + '"]') : null;
    if (target) {
      var li = target.closest("li") || target;
      li.scrollIntoView({ block: "start", behavior: "smooth" });
      var t2 = document.getElementById("ed-" + nx);
      if (t2)
        setTimeout(function () {
          t2.focus({ preventScroll: true });
        }, 350);
    } else if (info) {
      var row = document.querySelector('[data-body="' + info.it.id + '"] .endrow');
      if (row) row.scrollIntoView({ block: "center", behavior: "smooth" });
    }
  }
});

/* ================= polish layer 2 ================= */
var CHECKS = (window.PYCC_CONTENT || {}).checks || {},
  CHKL = (window.PYCC_CONTENT || {}).chk || {};
S.qc = S.qc || {};
S.qcOut = S.qcOut || {};
S.chk = S.chk || {};
S.alog = S.alog || [];
var COMPARE = {},
  FOCUS = null,
  REVIEW = {};
try {
  REVIEW = JSON.parse(localStorage.getItem("rscc.review") || "{}") || {};
} catch (e) {
  REVIEW = {};
}
function saveReview() {
  try {
    localStorage.setItem("rscc.review", JSON.stringify(REVIEW));
  } catch (e) {}
}

/* Another open tab of this course saved. Each tab writes its whole progress, so without this an older
   tab's next save would wipe out what the newer one did. Every change is written to localStorage as it
   happens, so the copy there is always the complete, newest one: take it. The page itself is redrawn
   when that won't get in the way: not while this tab is hidden or you're typing in it. */
var otherTabChanged = false;
function showOtherTabChanges() {
  var el = document.activeElement;
  if (document.hidden || (el && /^(TEXTAREA|INPUT|SELECT)$/.test(el.tagName))) {
    otherTabChanged = true;
    return;
  }
  otherTabChanged = false;
  render();
}
window.addEventListener("storage", function (e) {
  if (e.storageArea !== localStorage || e.newValue == null) return;
  try {
    if (e.key === KEY) S = cleanState(JSON.parse(e.newValue));
    else if (e.key === CODEKEY) CODE = cleanCode(JSON.parse(e.newValue));
    else if (e.key === "rscc.review") REVIEW = JSON.parse(e.newValue) || {};
    else return;
  } catch (err) {
    return;
  }
  showOtherTabChanges();
});
document.addEventListener("visibilitychange", function () {
  if (otherTabChanged) showOtherTabChanges();
});
document.addEventListener("focusout", function () {
  if (otherTabChanged) setTimeout(showOtherTabChanges, 0);
});

/* ---------- never lose typing when the page redraws ---------- */
function flushCode() {
  document.querySelectorAll("textarea[data-code]").forEach(function (ta) {
    if (!ta.dataset.touched) return;
    var id = ta.dataset.code;
    if (CODE[id] !== ta.value) {
      clearTimeout(codeTimers["l" + id]);
      codeSave(id, ta.value);
    }
  });
}
var _render = render;
render = function () {
  flushCode();
  _render();
};
var _refreshItem = refreshItem;
refreshItem = function (lid) {
  flushCode();
  _refreshItem(lid);
};

/* ---------- editor text size ---------- */
var EDFS = [0.78, 0.85, 0.95, 1.05, 1.15],
  edfs = 1;
try {
  var _f = parseInt(localStorage.getItem("rscc.edfs"), 10);
  if (_f >= 0 && _f < EDFS.length) edfs = _f;
} catch (e) {}
function applyEdfs() {
  document.documentElement.style.setProperty("--ed-fs", EDFS[edfs] + "rem");
  CHARW = 0;
}
applyEdfs();

/* ---------- error line ---------- */
var FILE_MARK = /^#\s*-{2,}\s*([\w./-]+\.(?:py|ini|cfg|txt|json|csv|toml|c|h|md))\s*-{2,}\s*$/gm;
function errorText(eid) {
  var r = RUNOUT[eid];
  if (!r) return "";
  if (LASTMODE[eid] !== "check") {
    if (r.con && r.con.err) return r.con.err;
    if (r.err) return r.err;
    return "";
  }
  if (r.err) return r.err;
  if (r.tests) {
    var f = r.tests.find(function (x) {
      return !x.ok && /line \d+/.test(x.msg || "");
    });
    return f ? f.msg : "";
  }
  return "";
}
function errorLine(code, txt) {
  var re = /File "([^"]+)", line (\d+)/g,
    m,
    hit = null,
    marks = [],
    mm;
  FILE_MARK.lastIndex = 0;
  while ((mm = FILE_MARK.exec(code)))
    marks.push({ name: mm[1], idx: mm.index, end: mm.index + mm[0].length });
  var pyMarks = marks.filter(function (x) {
    return /\.py$/.test(x.name);
  });
  while ((m = re.exec(txt))) {
    var file = m[1].split("/").pop(),
      n = +m[2];
    if (m[1].indexOf("/") >= 0 && !/^\/tmp\//.test(m[1])) continue; // a library file, not one of yours
    if (!marks.length) {
      if (file === "solution.py") hit = { file: file, line: n, abs: n };
      continue;
    }
    var mk =
      marks.find(function (x) {
        return x.name === file;
      }) || (file === "solution.py" && pyMarks.length ? pyMarks[pyMarks.length - 1] : null);
    if (!mk) continue;
    var L = code.slice(0, mk.idx).split("\n").length - 1,
      k = (code.slice(mk.end).match(/^\n+/) || [""])[0].length;
    hit = { file: file, line: n, abs: L + k + n };
  }
  return hit;
}
function markError(ta) {
  var eid = ta.dataset.code,
    txt = errorText(eid);
  if (!txt || LASTRUN[eid] == null || LASTRUN[eid] !== ta.value) return;
  var h = errorLine(ta.value, txt);
  if (!h) return;
  var total = ta.value.split("\n").length;
  if (h.abs < 1 || h.abs > total) return;
  var w = ta.closest(".cm"),
    inner = w.querySelector(".cm-inner");
  var bar = document.createElement("div");
  bar.className = "cm-errline";
  bar.style.top = "calc(10px + " + (h.abs - 1) + " * var(--cm-lhpx))";
  inner.insertBefore(bar, inner.firstChild);
  var g = w.querySelector(".cm-gut").children[h.abs - 1];
  if (g) g.classList.add("err");
  var p = document.createElement("p");
  p.className = "errjump";
  p.innerHTML =
    "<span>The error points to line " +
    h.abs +
    (h.file !== "solution.py" ? " (line " + h.line + " of " + esc(h.file) + ")" : "") +
    '.</span> <button type="button" class="linkbtn" data-act="gotoline" data-id="' +
    eid +
    '" data-line="' +
    h.abs +
    '">Go to line ' +
    h.abs +
    "</button>";
  w.insertAdjacentElement("afterend", p);
}
function clearError(ta) {
  var w = ta.closest(".cm");
  if (!w) return;
  w.querySelectorAll(".cm-errline").forEach(function (x) {
    x.remove();
  });
  w.querySelectorAll(".cm-gut .err").forEach(function (x) {
    x.classList.remove("err");
  });
  var n = w.nextElementSibling;
  if (n && n.classList.contains("errjump")) n.remove();
}
function gotoLine(eid, line) {
  var ta = document.getElementById("ed-" + eid);
  if (!ta) return;
  var lines = ta.value.split("\n"),
    a = 0;
  for (var k = 0; k < line - 1 && k < lines.length; k++) a += lines[k].length + 1;
  ta.focus({ preventScroll: true });
  ta.setSelectionRange(a, a + (lines[line - 1] || "").length);
  followCaret(ta);
  ta.closest(".cm").scrollIntoView({ block: "center", behavior: "smooth" });
}

/* ---------- compare with the model answer ---------- */
function canCompare(eid) {
  var info = exInfo(eid),
    c = info && info.c;
  if (!c || !c.solution) return false;
  var r = RUNOUT[eid];
  return (
    shownSol.has(eid) ||
    !!S.ex[eid] ||
    !!(
      r &&
      r.tests &&
      r.tests.every(function (x) {
        return x.ok;
      })
    )
  );
}
function codeLines(text, strip) {
  return text
    .replace(/\s+$/, "")
    .split("\n")
    .map(function (l) {
      if (!strip) return l.replace(/\s+$/, "");
      var q = null,
        out = "";
      for (var k = 0; k < l.length; k++) {
        var ch = l[k];
        if (q) {
          if (ch === q && l[k - 1] !== "\\") q = null;
        } else if (ch === "'" || ch === '"') {
          q = ch;
        } else if (ch === "/" && l[k + 1] === "/") {
          break;
        }
        out += ch;
      }
      return out.replace(/\s+$/, "");
    })
    .filter(function (l) {
      return !strip || l.trim();
    });
}
function diffLines(a, b) {
  var n = Math.min(a.length, 400),
    m = Math.min(b.length, 400),
    dp = [];
  for (var i = 0; i <= n; i++) {
    dp.push(new Array(m + 1).fill(0));
  }
  for (i = n - 1; i >= 0; i--)
    for (var j = m - 1; j >= 0; j--)
      dp[i][j] = a[i].trim() === b[j].trim() ? dp[i + 1][j + 1] + 1 : Math.max(dp[i + 1][j], dp[i][j + 1]);
  var out = [];
  i = 0;
  j = 0;
  while (i < n && j < m) {
    if (a[i].trim() === b[j].trim()) {
      out.push(["=", a[i], b[j]]);
      i++;
      j++;
    } else if (dp[i + 1][j] >= dp[i][j + 1]) {
      out.push(["-", a[i], null]);
      i++;
    } else {
      out.push(["+", null, b[j]]);
      j++;
    }
  }
  while (i < n) {
    out.push(["-", a[i++], null]);
  }
  while (j < m) {
    out.push(["+", null, b[j++]]);
  }
  return out;
}
var CMP_STRIP = true;
function compareHtml(eid, mine) {
  var info = exInfo(eid),
    model = info.c.solution;
  var d = diffLines(codeLines(mine, CMP_STRIP), codeLines(model, CMP_STRIP));
  var same = d.filter(function (x) {
      return x[0] === "=";
    }).length,
    only1 = d.filter(function (x) {
      return x[0] === "-";
    }).length,
    only2 = d.filter(function (x) {
      return x[0] === "+";
    }).length;
  // pair removed and added runs side by side
  var rows = [],
    k = 0;
  while (k < d.length) {
    if (d[k][0] === "=") {
      rows.push(d[k]);
      k++;
      continue;
    }
    var L = [],
      R = [];
    while (k < d.length && d[k][0] !== "=") {
      if (d[k][0] === "-") L.push(d[k][1]);
      else R.push(d[k][2]);
      k++;
    }
    for (var z = 0; z < Math.max(L.length, R.length); z++)
      rows.push(["~", L[z] != null ? L[z] : null, R[z] != null ? R[z] : null]);
  }
  function cell(t, cls) {
    return '<td class="' + cls + '">' + (t == null ? "" : "<code>" + hlPython(t) + "</code>") + "</td>";
  }
  var side = rows
    .map(function (r) {
      return (
        "<tr>" +
        (r[0] === "="
          ? cell(r[1], "s") + cell(r[2], "s")
          : cell(r[1], r[1] == null ? "e" : "m") + cell(r[2], r[2] == null ? "e" : "a")) +
        "</tr>"
      );
    })
    .join("");
  var uni = d
    .map(function (r) {
      var t = r[0] === "+" ? r[2] : r[1];
      return (
        '<div class="u ' +
        (r[0] === "=" ? "s" : r[0] === "-" ? "m" : "a") +
        '"><span>' +
        (r[0] === "=" ? " " : r[0] === "-" ? "\u2212" : "+") +
        "</span><code>" +
        hlPython(t) +
        "</code></div>"
      );
    })
    .join("");
  return (
    '<section class="cmp" aria-label="Your code compared with the model answer"><div class="cmp-h"><b>Your code and the model answer</b><span class="note">' +
    same +
    " lines match &middot; " +
    only1 +
    " only in yours &middot; " +
    only2 +
    ' only in the model answer</span><label class="cmp-opt"><input type="checkbox" data-act="cmpstrip"' +
    (CMP_STRIP ? " checked" : "") +
    "> Ignore comments and blank lines</label></div>" +
    '<div class="cmp-side"><table><thead><tr><th>Yours</th><th>Model answer</th></tr></thead><tbody>' +
    side +
    '</tbody></table></div><div class="cmp-uni">' +
    uni +
    '</div><p class="note">Different is not wrong. Look for a simpler step or a built-in you did not know, and keep your version if it is clearer to you.</p></section>'
  );
}

/* ---------- quick checks ---------- */
function outHidden(lid) {
  var qs = CHECKS[lid];
  if (!qs || S.qcOut[lid]) return false;
  return qs.some(function (q, k) {
    return q.kind === "predict" && S.qc[lid + "|" + k] == null;
  });
}
function quickChecks(i) {
  var qs = CHECKS[i.id];
  if (!qs || !qs.length) return "";
  return (
    '<section class="qc"><h4 class="lbl">Quick check' +
    (qs.length > 1 ? "s" : "") +
    "</h4>" +
    qs
      .map(function (q, k) {
        var key = i.id + "|" + k,
          ch = S.qc[key],
          done = ch != null;
        var opts = q.options
          .map(function (o, n) {
            var cls = done ? (n === q.answer ? " right" : n === ch ? " wrong" : "") : "";
            return (
              '<button type="button" class="qcopt' +
              cls +
              '" data-act="qc" data-id="' +
              esc(key) +
              '" data-n="' +
              n +
              '"' +
              (done ? " disabled" : "") +
              "><code>" +
              esc(o) +
              "</code></button>"
            );
          })
          .join("");
        return (
          '<div class="qcq"><p>' +
          esc(q.q) +
          '</p><div class="code"><pre><code class="language-rust">' +
          esc(q.code) +
          '</code></pre></div><div class="qcopts">' +
          opts +
          "</div>" +
          (done
            ? '<p class="qcx ' +
              (ch === q.answer ? "ok" : "no") +
              '"><b>' +
              (ch === q.answer ? "Right." : "Not quite.") +
              "</b> " +
              esc(q.explain) +
              "</p>"
            : "") +
          "</div>"
        );
      })
      .join("") +
    "</section>"
  );
}

/* ---------- checklists ---------- */
function checklistBlock(i, e) {
  var items = CHKL[e.id],
    spec = GRADE[e.id];
  if (!items || (spec && !spec.partial)) return "";
  var got = S.chk[e.id] || [],
    n = items.filter(function (_, k) {
      return got.indexOf(k) >= 0;
    }).length;
  return (
    '<div class="chkl"><p class="sublbl">Checklist &middot; ' +
    n +
    " of " +
    items.length +
    "</p><ul>" +
    items
      .map(function (t, k) {
        var on = got.indexOf(k) >= 0;
        return (
          '<li><label class="chk"><input type="checkbox" data-chki="' +
          e.id +
          "|" +
          k +
          '"' +
          (on ? " checked" : "") +
          "><span" +
          (on ? ' class="done"' : "") +
          ">" +
          esc(t) +
          "</span></label></li>"
        );
      })
      .join("") +
    "</ul>" +
    (n === items.length && !S.ex[e.id]
      ? '<div class="row"><button class="btn small primary" data-act="chkdone" data-id="' +
        e.id +
        '">Everything is done: tick off the exercise</button></div>'
      : "") +
    "</div>"
  );
}

/* ---------- reviews with tests ---------- */
function reviewEx(it) {
  return it.ex.find(function (x) {
    var g = GRADE[x.id];
    return g && !g.partial;
  });
}
function revStartBtn(it) {
  var x = reviewEx(it);
  return x
    ? '<button class="btn small primary" data-act="revstart" data-id="' +
        x.id +
        '" title="Solve ' +
        esc(x.t) +
        ' again from a blank editor. Passing the tests completes the review.">Review with tests</button>'
    : "";
}
function reviewBanner(e) {
  return (
    '<div class="revmode"><div><b>Review mode</b><span>Solve it again from the starter code, without hints or the solution. Passing all the tests completes the review.</span></div><div class="row"><button class="btn small" data-act="revcancel" data-id="' +
    e.id +
    '">Stop and restore my earlier answer</button></div></div>'
  );
}
function startReview(eid) {
  var info = exInfo(eid);
  if (!info) return;
  REVIEW[eid] = { lid: info.it.id, backup: CODE[eid] != null ? CODE[eid] : null, at: today() };
  saveReview();
  codeSave(eid, (GRADE[eid] && GRADE[eid].starter) || "");
  delete RUNOUT[eid];
  shownSol.delete(eid);
  openItem(info.it.id);
  setTimeout(function () {
    var el = document.querySelector('[data-ed="' + eid + '"]');
    if (el) {
      el.closest("li").scrollIntoView({ block: "start" });
      var t = document.getElementById("ed-" + eid);
      if (t) t.focus({ preventScroll: true });
    }
  }, 200);
}
function stopReview(eid, restore) {
  var rv = REVIEW[eid];
  if (!rv) return;
  if (restore && rv.backup != null) codeSave(eid, rv.backup);
  delete REVIEW[eid];
  saveReview();
  delete RUNOUT[eid];
  refreshItem(rv.lid);
}
function finishReview(eid) {
  var rv = REVIEW[eid];
  if (!rv) return;
  delete REVIEW[eid];
  saveReview();
  if (S.rev[rv.lid]) reviewItem(rv.lid);
  else {
    toast("Review passed.");
    refreshItem(rv.lid);
  }
}

/* ---------- attempts and weekly report ---------- */
function logAttempt(eid, tests) {
  var p = tests.filter(function (x) {
      return x.ok;
    }).length,
    f = tests.find(function (x) {
      return !x.ok;
    });
  S.alog.push([today(), eid, p, tests.length, f ? String(f.name).slice(0, 80) : ""]);
  if (S.alog.length > 600) S.alog = S.alog.slice(-600);
}
function weekStats(from, to) {
  function inR(d) {
    return d >= from && d <= to;
  }
  var lessons = Object.keys(S.done).filter(function (k) {
    return inR(S.done[k]);
  });
  var exs = Object.keys(S.ex).filter(function (k) {
    return inR(S.ex[k]);
  });
  var att = S.alog.filter(function (a) {
    return inR(a[0]);
  });
  var first = {},
    fails = {},
    lastFail = {};
  S.alog.forEach(function (a) {
    if (!(a[1] in first)) first[a[1]] = a;
  });
  att.forEach(function (a) {
    if (a[2] < a[3]) {
      fails[a[1]] = (fails[a[1]] || 0) + 1;
      lastFail[a[1]] = a[4];
    }
  });
  var firstNow = Object.keys(first).filter(function (k) {
    return inR(first[k][0]);
  });
  var firstOk = firstNow.filter(function (k) {
    return first[k][2] === first[k][3];
  }).length;
  var hard = Object.keys(fails)
    .sort(function (a, b) {
      return fails[b] - fails[a];
    })
    .slice(0, 3)
    .map(function (k) {
      return { id: k, n: fails[k], t: lastFail[k] };
    });
  return {
    lessons: lessons,
    exs: exs,
    att: att.length,
    first: firstNow.length,
    firstOk: firstOk,
    hard: hard,
  };
}
function weeklyReport() {
  var t = today(),
    from = addDays(t, -6),
    pf = addDays(t, -13),
    pt = addDays(t, -7);
  var w = weekStats(from, t),
    p = weekStats(pf, pt);
  function delta(a, b) {
    var d = a - b;
    return d > 0
      ? '<small class="up">+' + d + " vs last week</small>"
      : d < 0
        ? '<small class="down">' + d + " vs last week</small>"
        : "<small>same as last week</small>";
  }
  var due = dueReviews().length;
  var hard = w.hard
    .map(function (h) {
      var info = exInfo(h.id);
      if (!info) return "";
      return (
        '<li><button data-act="open" data-id="' +
        esc(info.it.id) +
        '"><b>' +
        esc(h.id + " " + info.e.t) +
        "</b><span>" +
        h.n +
        (h.n === 1 ? " failed submission" : " failed submissions") +
        (h.t ? " &middot; last failed test: " + esc(h.t) : "") +
        "</span></button></li>"
      );
    })
    .join("");
  var mods = {};
  w.hard.forEach(function (h) {
    var info = exInfo(h.id);
    if (info) mods[info.it.mod.id] = info.it.mod;
  });
  var revisit = Object.keys(mods)
    .map(function (k) {
      var m = mods[k];
      return (
        '<button class="btn small" data-act="openmod" data-id="' +
        m.id +
        '">' +
        esc(m.n + " " + m.t) +
        "</button>"
      );
    })
    .join("");
  var digest =
    "Last 7 days: " +
    w.lessons.length +
    (w.lessons.length === 1 ? " lesson" : " lessons") +
    ", " +
    w.exs.length +
    (w.exs.length === 1 ? " exercise" : " exercises");
  return (
    '<details class="panel report"><summary><span><b>Weekly report</b><span class="note">' +
    esc(digest) +
    '</span></span></summary><div class="rep">' +
    '<dl class="repst"><div><dt>Lessons finished</dt><dd>' +
    w.lessons.length +
    " " +
    delta(w.lessons.length, p.lessons.length) +
    "</dd></div><div><dt>Exercises done</dt><dd>" +
    w.exs.length +
    " " +
    delta(w.exs.length, p.exs.length) +
    "</dd></div></dl>" +
    (hard ? '<h3>Trickiest this week</h3><ul class="hardl">' + hard + "</ul>" : "") +
    (revisit || due
      ? '<h3>Worth revisiting</h3><div class="row">' +
        revisit +
        (due
          ? '<button class="btn small" data-act="reviews">' +
            due +
            (due === 1 ? " review due" : " reviews due") +
            "</button>"
          : "") +
        "</div>"
      : "") +
    "</div></details>"
  );
}

/* ---------- help when the TA is not available ---------- */
var LESSON_WORDS = null;
function words(t) {
  return (t.toLowerCase().match(/[a-z_][a-z0-9_]{3,}/g) || []).filter(function (w) {
    return STOP.indexOf(w) < 0;
  });
}
var STOP = [
  "with",
  "that",
  "this",
  "from",
  "your",
  "then",
  "into",
  "each",
  "they",
  "them",
  "what",
  "when",
  "which",
  "will",
  "have",
  "more",
  "make",
  "print",
  "write",
  "using",
  "program",
  "function",
  "numbers",
  "value",
  "values",
  "list",
  "file",
  "code",
  "python",
  "lesson",
  "first",
  "next",
  "show",
  "their",
  "there",
  "these",
  "about",
  "only",
  "other",
  "like",
  "than",
  "some",
  "until",
  "after",
  "before",
];
function related(i) {
  if (!LESSON_WORDS) {
    LESSON_WORDS = {};
    ITEMS.forEach(function (it) {
      var ws = {};
      words(
        it.t +
          " " +
          it.learn +
          " " +
          it.ex
            .map(function (x) {
              return x.t + " " + x.p;
            })
            .join(" "),
      ).forEach(function (w) {
        ws[w] = 1;
      });
      LESSON_WORDS[it.id] = ws;
    });
  }
  var mine = LESSON_WORDS[i.id];
  return ITEMS.filter(function (o) {
    return o !== i && o.mod !== i.mod && o.kind !== "project";
  })
    .map(function (o) {
      var sc = 0,
        ow = LESSON_WORDS[o.id];
      for (var w in mine) if (ow[w]) sc++;
      return { o: o, sc: sc + (S.done[o.id] ? 0.5 : 0) };
    })
    .filter(function (x) {
      return x.sc >= 2;
    })
    .sort(function (a, b) {
      return b.sc - a.sc;
    })
    .slice(0, 3)
    .map(function (x) {
      return x.o;
    });
}
function stuckBlock(i) {
  var rel = related(i);
  return (
    '<section class="stuck"><h4 class="lbl" style="margin:0">Stuck?</h4><ol><li>Open the next hint on the exercise. Each one gives a little more away.</li><li>Open the worked example in the Rust Playground and change one thing at a time.</li><li>Read the compiler error from the top: it names the line and usually the fix. <code>rustc --explain E0382</code> explains any error code.</li>' +
    (rel.length
      ? "<li>These lessons cover similar ground: " +
        rel
          .map(function (o) {
            return (
              '<button class="linkbtn" data-act="open" data-id="' +
              esc(o.id) +
              '">' +
              esc(o.id + " " + o.t) +
              "</button>"
            );
          })
          .join(", ") +
        ".</li>"
      : "") +
    '</ol><p class="note">The TA can answer questions in the online version of this course.</p></section>'
  );
}

/* ---------- focus mode ---------- */
function setFocus(id) {
  FOCUS = id;
  document.documentElement.classList.toggle("focusing", !!id);
  document.querySelectorAll("details.item.focused").forEach(function (d) {
    d.classList.remove("focused");
  });
  var bar = document.getElementById("focusbar");
  if (id) {
    var d = document.querySelector('details.item[data-item="' + id + '"]');
    if (d) {
      d.classList.add("focused");
      if (!d.open) {
        d.open = true;
      }
      d.scrollIntoView({ block: "start" });
    }
    if (!bar) {
      bar = document.createElement("button");
      bar.id = "focusbar";
      bar.type = "button";
      bar.dataset.act = "focus";
      bar.innerHTML = "Leave focus mode <kbd>Esc</kbd>";
      document.body.appendChild(bar);
    }
    bar.hidden = false;
  } else if (bar) bar.hidden = true;
  document.querySelectorAll(".focusbtn").forEach(function (b) {
    b.textContent = FOCUS === b.dataset.id ? "Leave focus mode" : "Focus mode";
  });
}
var _hl2 = highlight;
highlight = function (root) {
  _hl2(root);
  if (FOCUS) {
    var d = document.querySelector('details.item[data-item="' + FOCUS + '"]');
    if (d) d.classList.add("focused");
    else setFocus(null);
  }
};
window.addEventListener("hashchange", function () {
  if (FOCUS) setFocus(null);
});
document.addEventListener("keydown", function (e) {
  if (e.key === "Escape" && FOCUS && !e.defaultPrevented && !document.querySelector("#pal:not([hidden])")) {
    setFocus(null);
  }
});

/* ---------- download all answers ---------- */
var CRC = null;
function crc32(b) {
  if (!CRC) {
    CRC = new Uint32Array(256);
    for (var n = 0; n < 256; n++) {
      var c = n;
      for (var k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
      CRC[n] = c >>> 0;
    }
  }
  var x = 0xffffffff;
  for (var i = 0; i < b.length; i++) x = CRC[(x ^ b[i]) & 255] ^ (x >>> 8);
  return (x ^ 0xffffffff) >>> 0;
}
function zip(files) {
  var enc = new TextEncoder(),
    parts = [],
    central = [],
    off = 0,
    now = new Date();
  var dt = ((now.getHours() << 11) | (now.getMinutes() << 5) | (now.getSeconds() >> 1)) & 0xffff,
    dd = (((now.getFullYear() - 1980) << 9) | ((now.getMonth() + 1) << 5) | now.getDate()) & 0xffff;
  files.forEach(function (f) {
    var name = enc.encode(f.name),
      data = enc.encode(f.text),
      crc = crc32(data);
    var h = new DataView(new ArrayBuffer(30));
    h.setUint32(0, 0x04034b50, true);
    h.setUint16(4, 20, true);
    h.setUint16(6, 0x0800, true);
    h.setUint16(8, 0, true);
    h.setUint16(10, dt, true);
    h.setUint16(12, dd, true);
    h.setUint32(14, crc, true);
    h.setUint32(18, data.length, true);
    h.setUint32(22, data.length, true);
    h.setUint16(26, name.length, true);
    h.setUint16(28, 0, true);
    parts.push(new Uint8Array(h.buffer), name, data);
    var c = new DataView(new ArrayBuffer(46));
    c.setUint32(0, 0x02014b50, true);
    c.setUint16(4, 20, true);
    c.setUint16(6, 20, true);
    c.setUint16(8, 0x0800, true);
    c.setUint16(10, 0, true);
    c.setUint16(12, dt, true);
    c.setUint16(14, dd, true);
    c.setUint32(16, crc, true);
    c.setUint32(20, data.length, true);
    c.setUint32(24, data.length, true);
    c.setUint16(28, name.length, true);
    c.setUint32(42, off, true);
    central.push(new Uint8Array(c.buffer), name);
    off += 30 + name.length + data.length;
  });
  var csize = central.reduce(function (a, b) {
      return a + b.length;
    }, 0),
    e = new DataView(new ArrayBuffer(22));
  e.setUint32(0, 0x06054b50, true);
  e.setUint16(8, files.length, true);
  e.setUint16(10, files.length, true);
  e.setUint32(12, csize, true);
  e.setUint32(16, off, true);
  var all = parts.concat(central, [new Uint8Array(e.buffer)]),
    len = all.reduce(function (a, b) {
      return a + b.length;
    }, 0),
    out = new Uint8Array(len),
    p = 0;
  all.forEach(function (b) {
    out.set(b, p);
    p += b.length;
  });
  return out;
}
function slug(t) {
  return (
    t
      .toLowerCase()
      .replace(/[^a-z0-9]+/g, "-")
      .replace(/^-|-$/g, "")
      .slice(0, 40) || "answer"
  );
}
var EXT = {
  rust: ".rs",
  python: ".py",
  pycon: ".py",
  bash: ".sh",
  shell: ".sh",
  markdown: ".md",
  md: ".md",
  text: ".txt",
  yaml: ".yaml",
  toml: ".toml",
  sql: ".sql",
  xml: ".xml",
  ini: ".ini",
  json: ".json",
};
function answerFiles() {
  var files = [],
    list = [];
  ITEMS.forEach(function (it) {
    it.ex.forEach(function (x) {
      var v = CODE[x.id];
      if (v == null || !v.trim()) return;
      var g = GRADE[x.id];
      if (g && g.starter && v.trim() === g.starter.trim()) return;
      var c = exC(it.id, x.id) || {},
        lang = c.lang || "rust";
      var dir =
        "rust-course-answers/" +
        ({ F: "track1-foundations", A: "track2-advanced", P: "track3-portfolio" }[it.mod.track] || "other") +
        "/" +
        it.mod.n +
        "-" +
        slug(it.mod.t) +
        "/";
      var base = x.id.replace(/\./g, "_") + "-" + slug(x.t),
        marks = [],
        m;
      FILE_MARK.lastIndex = 0;
      while ((m = FILE_MARK.exec(v))) marks.push({ name: m[1], idx: m.index, end: m.index + m[0].length });
      if (marks.length > 1 && (lang === "python" || lang === "pycon")) {
        marks.forEach(function (mk, k) {
          files.push({
            name: dir + base + "/" + mk.name,
            text: v
              .slice(mk.end, k + 1 < marks.length ? marks[k + 1].idx : v.length)
              .replace(/^\n+/, "")
              .replace(/\s*$/, "\n"),
          });
        });
      } else {
        var ext = lang === "dockerfile" ? "" : EXT[lang] || ".txt";
        files.push({
          name: dir + base + (lang === "dockerfile" ? "/Dockerfile" : ext),
          text: (lang === "rust" ? "// " : "# ") + x.id + " " + x.t + "\n" + v.replace(/\s*$/, "\n"),
        });
      }
      list.push("- " + x.id + " " + x.t + (S.ex[x.id] ? " (done)" : ""));
    });
  });
  if (files.length)
    files.unshift({
      name: "rust-course-answers/README.md",
      text:
        "# My Rust Course answers\n\nExported " +
        today() +
        ". " +
        list.length +
        " exercises.\n\n" +
        list.join("\n") +
        "\n",
    });
  return files;
}
async function downloadAnswers() {
  var files = answerFiles();
  if (!files.length) {
    toast("No answers written yet.");
    return;
  }
  if (!DL) {
    toast("Downloads are not available in this view.");
    return;
  }
  try {
    await DL.save({ filename: "rust-course-answers-" + today() + ".zip", data: zip(files) });
    toast("Saved " + (files.length - 1) + " files");
  } catch (e) {
    if (e && e.code === "declined") return;
    toast("Could not save the file here.");
  }
}

/* DLTESTS:BEGIN */
var GRADER_SRC = null;
function graderSrc() {
  if (GRADER_SRC) return Promise.resolve(GRADER_SRC);
  return fetch("py-worker.js")
    .then(function (r) {
      if (!r.ok) throw new Error("status " + r.status);
      return r.text();
    })
    .then(function (t) {
      var m = t.match(/^const GRADER = (".*");\s*$/m);
      if (!m) throw new Error("grader not found");
      GRADER_SRC = JSON.parse(m[1]);
      return GRADER_SRC;
    });
}
function pyTestFile(eid, info, spec, src) {
  var q = function (s) {
    return JSON.stringify(s);
  };
  return (
    '"""Tests for exercise ' +
    eid +
    " (" +
    info.e.t.replace(/"/g, "'") +
    ") from the Python Course.\n\n" +
    "Your answer is in solution.py next to this file. Edit it, then run:\n\n    python -m pytest -q\n\n" +
    'These are the same tests the course page runs, checked by the course\'s own grader\n(embedded at the bottom of this file). Needs pytest (pip install pytest). The course runs Python 3.14;\nmost exercises also work on 3.10 or newer.\n"""\n' +
    "import json\nimport pathlib\n\nimport pytest\n\nHERE = pathlib.Path(__file__).resolve().parent\n" +
    "SPEC = json.loads(" +
    q(JSON.stringify({ main: !!spec.main, cases: spec.cases })) +
    ")\n\n\n" +
    '@pytest.mark.parametrize("case", SPEC["cases"], ids=[c.get("name", str(i)) for i, c in enumerate(SPEC["cases"])])\n' +
    "def test_exercise(case):\n" +
    '    code = (HERE / "solution.py").read_text(encoding="utf-8")\n' +
    '    result = json.loads(_GRADER["grade"](code, {"main": SPEC["main"], "cases": [case]}))[0]\n' +
    '    if not result["ok"]:\n' +
    '        msg = result["msg"]\n' +
    '        if result.get("detail"):\n' +
    '            msg += "\\n" + "\\n".join(result["detail"])\n' +
    '        if result.get("out"):\n' +
    '            msg += "\\n--- your program printed ---\\n" + result["out"]\n' +
    "        pytest.fail(msg, pytrace=False)\n\n\n" +
    "# The course grader, unchanged. It runs your code fresh for every test in a temporary folder.\n" +
    "GRADER_SOURCE = " +
    q(src) +
    "\n" +
    '_GRADER = {"__name__": "course_grader"}\n' +
    'exec(compile(GRADER_SOURCE, "course_grader.py", "exec"), _GRADER)\n'
  );
}
function testBundle(eid, code) {
  var info = exInfo(eid),
    spec = GRADE[eid];
  if (!info || !spec) return Promise.reject(new Error("no tests"));
  var dir = eid.replace(/\./g, "_") + "-" + slug(info.e.t),
    crate = "ex_" + eid.toLowerCase().replace(/[^a-z0-9]+/g, "_");
  var body = code && code.trim() ? code : spec.starter || "";
  var head =
    "// " +
    eid +
    " " +
    info.e.t +
    " (Rust Course)\n// " +
    (spec.mutation
      ? "The code under test is at the top; your tests follow it. cargo test runs them against the real code\n// (the course page also runs them against planted bugs)."
      : "Your code is at the top; the course's hidden tests are in mod grader_tests at the bottom.") +
    "\n// Run: cargo test        Style notes: cargo clippy --all-targets\n\n";
  var toml =
    '[package]\nname = "' +
    crate +
    '"\nversion = "0.1.0"\nedition = "2024"\n\n[dependencies]\n\n[lints.rust]\ndead_code = "allow"\nunused = "allow"\n';
  var readme =
    "# " +
    eid +
    " " +
    info.e.t +
    "\n\nThis folder is a Cargo project with your answer and " +
    (spec.mutation ? "the code your tests check" : "the same tests the course runs") +
    ".\n\n```\ncargo test\n```\n\nEdit `src/lib.rs` until every test passes, then paste your code back into the course page.\nNeeds Rust 1.85 or newer (edition 2024): https://rustup.rs\n";
  return Promise.resolve({
    name: dir + "-cargo.zip",
    files: [
      { name: dir + "/Cargo.toml", text: toml },
      { name: dir + "/README.md", text: readme },
      {
        name: dir + "/src/lib.rs",
        text: (head + rsWithTests(eid, body))
          .replace(/include_str!\("exercise\.rs"\)/g, 'include_str!("lib.rs")')
          .replace(/\s*$/, "\n"),
      },
    ],
  });
}
async function downloadTests(eid) {
  if (!DL) {
    toast("Downloads are not available in this view.");
    return;
  }
  var ta = document.getElementById("ed-" + eid),
    code = ta ? ta.value : CODE[eid] || "";
  var b;
  try {
    b = await testBundle(eid, code);
  } catch (e) {
    toast("Couldn't build the test files here.");
    return;
  }
  try {
    await DL.save({ filename: b.name, data: zip(b.files) });
    toast("Saved " + b.name + ". Unzip it and run cargo test in the folder.");
  } catch (e) {
    if (e && e.code === "declined") return;
    toast("Could not save the file here.");
  }
}
document.addEventListener("click", function (e) {
  var b = e.target.closest && e.target.closest('[data-act="dltests"]');
  if (!b) return;
  downloadTests(b.dataset.id);
});
function testsDownloadable(spec) {
  return !!(spec && (spec.tests || spec.play));
}
/* DLTESTS:END */
/* TRYIT:BEGIN */
/* RSRUN:BEGIN */
var RS_SRC = {};
function rsTryBlock(key, x) {
  RS_SRC[key] = x.code;
  var rows = Math.min(26, Math.max(5, x.code.split("\n").length + 1));
  return (
    '<details class="tryit"><summary>Try it: run this example here, then change it</summary>' +
    '<label class="sr-only" for="rtry-' +
    esc(key) +
    '">Example code to edit</label>' +
    '<textarea class="try-ed" id="rtry-' +
    esc(key) +
    '" rows="' +
    rows +
    '" spellcheck="false" autocapitalize="off" autocomplete="off">' +
    esc(x.code) +
    "</textarea>" +
    '<div class="try-row"><button type="button" class="btn small primary" data-act="rstryrun" data-key="' +
    esc(key) +
    '">Run</button>' +
    '<button type="button" class="btn small" data-act="rstryreset" data-key="' +
    esc(key) +
    '">Reset</button>' +
    '<span class="note">Compiled with ' +
    esc(RSG.version || "your Rust") +
    " on this computer. Nothing here is graded or saved.</span></div>" +
    '<pre class="try-out" role="status" aria-live="polite" hidden></pre></details>'
  );
}
document.addEventListener("click", function (e) {
  var b = e.target.closest && e.target.closest('[data-act="rstryrun"],[data-act="rstryreset"]');
  if (!b) return;
  var box = b.closest(".tryit"),
    ta = box.querySelector(".try-ed"),
    out = box.querySelector(".try-out");
  if (b.dataset.act === "rstryreset") {
    ta.value = RS_SRC[b.dataset.key] || "";
    out.hidden = true;
    out.textContent = "";
    return;
  }
  out.hidden = false;
  out.className = "try-out";
  out.textContent = "Compiling…";
  b.disabled = true;
  fetch("api/run", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ code: ta.value }),
  })
    .then(function (r) {
      return r.json();
    })
    .then(function (j) {
      b.disabled = false;
      if (j.error) {
        out.textContent = j.error;
        out.classList.add("err");
        return;
      }
      var t = j.stdout || "";
      if (j.stderr) t += (t && !/\n$/.test(t) ? "\n" : "") + j.stderr;
      if (j.code && j.code !== 0 && !/stopped after/.test(j.stderr || ""))
        t += (t ? "\n" : "") + "[the program exited with code " + j.code + "]";
      out.textContent = t || "(The program ran and printed nothing.)";
      if (j.code) out.classList.add("err");
    })
    .catch(function () {
      b.disabled = false;
      out.textContent = "Couldn't reach the course app. Is start.py still running?";
      out.classList.add("err");
    });
});
/* RSRUN:END */
var TRY_PY = false,
  TRY_SRC = {};
function tryBlock(key, x) {
  if (x.lang === "rust" && RSG.ok && x.code && /\bfn main\b/.test(x.code) && typeof rsTryBlock === "function")
    return rsTryBlock(key, x);
  if (!TRY_PY || (x.lang || "python") !== "python" || !x.code) return "";
  TRY_SRC[key] = x.code;
  var rows = Math.min(24, Math.max(4, x.code.split("\n").length + 1));
  return (
    '<details class="tryit"><summary>Try it: run this example, then change it</summary>' +
    '<label class="sr-only" for="try-' +
    esc(key) +
    '">Example code to edit</label>' +
    '<textarea class="try-ed" id="try-' +
    esc(key) +
    '" data-try="' +
    esc(key) +
    '" rows="' +
    rows +
    '" spellcheck="false" autocapitalize="off" autocomplete="off">' +
    esc(x.code) +
    "</textarea>" +
    '<div class="try-in"' +
    (/\binput\(/.test(x.code.replace(/fileinput\.input\(/g, "")) ? "" : " hidden") +
    '><label for="tryin-' +
    esc(key) +
    '">Input: one line for each answer the program asks for</label>' +
    '<textarea class="try-stdin" id="tryin-' +
    esc(key) +
    '" rows="2" spellcheck="false">' +
    esc((x.stdin || "").replace(/\n$/, "")) +
    "</textarea></div>" +
    '<div class="try-row"><button type="button" class="btn small primary" data-act="tryrun" data-key="' +
    esc(key) +
    '">Run</button>' +
    '<button type="button" class="btn small" data-act="tryreset" data-key="' +
    esc(key) +
    '">Reset</button>' +
    '<span class="note">Runs in the page (Python 3.14). Nothing here is graded or saved.</span></div>' +
    '<pre class="try-out" data-tryout="' +
    esc(key) +
    '" role="status" aria-live="polite" hidden></pre></details>'
  );
}
document.addEventListener("click", function (e) {
  var b = e.target.closest && e.target.closest('[data-act="tryrun"],[data-act="tryreset"]');
  if (!b) return;
  var key = b.dataset.key,
    box = b.closest(".tryit"),
    ta = box.querySelector(".try-ed"),
    out = box.querySelector(".try-out");
  var inBox = box.querySelector(".try-in"),
    stdinEl = box.querySelector(".try-stdin");
  if (b.dataset.act === "tryreset") {
    ta.value = TRY_SRC[key] || "";
    stdinEl.value = stdinEl.defaultValue;
    out.hidden = true;
    out.textContent = "";
    return;
  }
  var asks = /\binput\(/.test(ta.value.replace(/fileinput\.input\(/g, ""));
  if (asks && inBox.hidden) {
    inBox.hidden = false;
  }
  var stdin = stdinEl.value ? stdinEl.value.replace(/\n?$/, "\n") : "";
  out.hidden = false;
  out.className = "try-out";
  out.textContent = PY.w ? "Running..." : "Loading Python (first time only, about 14 MB)...";
  b.disabled = true;
  pyCall({ type: "run", code: ta.value, stdin: stdin }, 15000).then(
    function (res) {
      b.disabled = false;
      if (res.timeout) {
        out.textContent = "Stopped after 15 seconds. Check for a loop that never ends.";
        out.classList.add("err");
        return;
      }
      if (res.error) {
        out.textContent = res.error;
        out.classList.add("err");
        return;
      }
      var r = JSON.parse(res.result),
        err = r.err || "";
      if (/EOFError/.test(err))
        err +=
          "\n\nThe program asked for more answers than the Input box has. Add one line for each input() call, then press Run again.";
      var text = (r.out || "") + (err ? (r.out && !/\n$/.test(r.out) ? "\n" : "") + err : "");
      out.textContent = text || "(no output)";
      if (r.err) out.classList.add("err");
    },
    function () {
      b.disabled = false;
      out.textContent = "Python could not start in this browser. Copy the code and run it on your computer.";
      out.classList.add("err");
    },
  );
});
document.addEventListener(
  "keydown",
  function (e) {
    var ta = e.target;
    if (!ta || !ta.classList || !ta.classList.contains("try-ed")) return;
    if (e.key === "Tab" && !e.shiftKey && !e.ctrlKey && !e.metaKey && !e.altKey) {
      e.preventDefault();
      var s = ta.selectionStart;
      ta.setRangeText("    ", s, ta.selectionEnd, "end");
    } else if (e.key === "Enter" && (e.ctrlKey || e.metaKey)) {
      e.preventDefault();
      var btn = ta.closest(".tryit").querySelector('[data-act="tryrun"]');
      if (btn && !btn.disabled) btn.click();
    } else if (e.key === "Escape") {
      ta.blur();
    }
  },
  true,
);
/* TRYIT:END */
/* ---------- events ---------- */
document.addEventListener("click", function (e) {
  var b = e.target.closest("[data-act]");
  if (!b || b.tagName === "INPUT") return;
  var a = b.dataset.act,
    id = b.dataset.id;
  if (a === "edfs") {
    edfs = Math.max(0, Math.min(EDFS.length - 1, edfs + +b.dataset.v));
    try {
      localStorage.setItem("rscc.edfs", String(edfs));
    } catch (_) {}
    applyEdfs();
  } else if (a === "gotoline") gotoLine(id, +b.dataset.line);
  else if (a === "copycode") {
    var ta = document.getElementById("ed-" + id),
      v = ta ? ta.value : "";
    if (navigator.clipboard && navigator.clipboard.writeText) {
      navigator.clipboard.writeText(v).then(
        function () {
          toast("Code copied");
        },
        function () {
          ta.focus();
          ta.select();
          toast("Press " + MODK + "+C to copy");
        },
      );
    } else {
      ta.focus();
      ta.select();
      toast("Press " + MODK + "+C to copy");
    }
  } else if (a === "compare") {
    if (COMPARE[id]) delete COMPARE[id];
    else COMPARE[id] = 1;
    var inf = exInfo(id);
    if (inf) refreshItem(inf.it.id);
  } else if (a === "qc") {
    var p = id.split("|"),
      lid = p[0];
    if (S.qc[id] == null) {
      S.qc[id] = +b.dataset.n;
      save();
      refreshItem(lid);
    }
  } else if (a === "showout") {
    S.qcOut[id] = 1;
    save();
    refreshItem(id);
  } else if (a === "dxout") {
    S.qcOut[id] = 1;
    save();
    refreshItem(id.split("|")[0]);
  } else if (a === "chkdone") {
    if (!S.ex[id]) {
      S.ex[id] = today();
      bump(1);
      save();
    }
    var inf2 = exInfo(id);
    if (inf2) refreshItem(inf2.it.id);
    toast("Exercise ticked off.");
  } else if (a === "revstart") startReview(id);
  else if (a === "revcancel") stopReview(id, true);
  else if (a === "focus") {
    setFocus(FOCUS === id || !id ? null : id);
  } else if (a === "zipcode") downloadAnswers();
});
document.addEventListener("change", function (e) {
  var el = e.target;
  if (!el || !el.dataset) return;
  if (el.dataset.chki) {
    var p = el.dataset.chki.split("|"),
      eid = p[0],
      k = +p[1],
      got = (S.chk[eid] = S.chk[eid] || []);
    var at = got.indexOf(k);
    if (el.checked && at < 0) got.push(k);
    else if (!el.checked && at >= 0) got.splice(at, 1);
    save();
    var inf = exInfo(eid);
    if (inf) refreshItem(inf.it.id);
  } else if (el.dataset.act === "cmpstrip") {
    CMP_STRIP = el.checked;
    var cm = el.closest(".ed");
    var t = cm && cm.querySelector("textarea.code-ed");
    if (t) {
      var inf3 = exInfo(t.dataset.code);
      if (inf3) refreshItem(inf3.it.id);
    }
  }
});

/* LEARN:BEGIN */
var FC_INT = [1, 3, 7, 14, 30, 60],
  FCS = null;
function fcAll() {
  var out = [];
  ITEMS.forEach(function (i) {
    if (!S.done[i.id]) return;
    (CHECKS[i.id] || []).forEach(function (q, k) {
      out.push({
        key: i.id + "|" + k,
        it: i,
        q: q.q,
        code: q.code || "",
        options: q.options,
        answer: q.answer,
        explain: q.explain,
        md: false,
      });
    });
    var d = DEEP[i.id];
    if (d && d.examples)
      d.examples.forEach(function (x, k) {
        var c = x.check;
        if (!c) return;
        out.push({
          key: i.id + "|x" + k,
          it: i,
          q: c.q,
          code: x.code || "",
          options: c.options,
          answer: c.answer,
          explain: c.explain,
          md: true,
        });
      });
  });
  return out;
}
function fcState(c) {
  S.fc = S.fc || {};
  var f = S.fc[c.key];
  if (f) return f;
  var ch = S.qc[c.key],
    t = today();
  if (ch != null && ch !== c.answer) return { box: 0, due: t, implicit: 1 };
  if (ch == null) return { box: 0, due: t, implicit: 1 };
  var base = S.done[c.it.id] || t;
  return { box: 1, due: addDays(base, FC_INT[1]), implicit: 1 };
}
function fcDue() {
  var t = today();
  return fcAll().filter(function (c) {
    return fcState(c).due <= t;
  });
}
function fcPanel() {
  var all = fcAll(),
    t = today();
  if (!all.length)
    return '<section class="panel" id="fcpanel"><h2>Flashcards</h2><p class="note">Finish a lesson and its quick checks become flashcards here, brought back on a spaced schedule (1, 3, 7, 14, 30 and 60 days).</p></section>';
  var due = all.filter(function (c) {
      return fcState(c).due <= t;
    }),
    boxes = [0, 0, 0, 0, 0, 0];
  all.forEach(function (c) {
    boxes[Math.min(5, fcState(c).box)]++;
  });
  var mx = Math.max.apply(null, boxes) || 1;
  var bx =
    '<div class="fc-boxes" role="img" aria-label="Cards per box: ' +
    boxes.join(", ") +
    '">' +
    boxes
      .map(function (n, k) {
        return (
          '<span><i style="height:' +
          Math.max(3, Math.round((n / mx) * 26)) +
          'px"></i>' +
          (k === 5 ? "60d" : FC_INT[k] + "d") +
          " <em>" +
          n +
          "</em></span>"
        );
      })
      .join("") +
    "</div>";
  var body;
  if (FCS && FCS.q.length) {
    body = fcCard();
  } else if (FCS && FCS.fin) {
    body =
      '<div class="fc-done" role="status">Session done: ' +
      FCS.right +
      " of " +
      FCS.seen +
      " right. Cards you missed come back tomorrow.</div>";
  } else body = "";
  return (
    '<section class="panel" id="fcpanel"><h2>Flashcards</h2><div class="fc-top"><span class="n">' +
    due.length +
    '</span><span class="s">' +
    (due.length
      ? "card" + (due.length === 1 ? "" : "s") + " due today, from " + all.length + " in your deck."
      : "Nothing due. " + all.length + " cards in your deck.") +
    "</span>" +
    (FCS && FCS.q.length
      ? ""
      : '<button type="button" class="btn' +
        (due.length ? " primary" : "") +
        '" data-act="fcstart"' +
        (due.length ? "" : ' data-v="all"') +
        ">" +
        (due.length ? "Review " + Math.min(due.length, 20) + " now" : "Practise anyway") +
        "</button>") +
    "</div>" +
    bx +
    body +
    "</section>"
  );
}
function fcCard() {
  var c = FCS.q[0],
    ch = FCS.pick,
    done = ch != null,
    f = fcState(c);
  var opts = c.options
    .map(function (o, n) {
      var cls = done ? (n === c.answer ? " right" : n === ch ? " wrong" : "") : "";
      return (
        '<button type="button" class="qcopt' +
        (c.md ? " dxopt" : "") +
        cls +
        '" data-act="fcpick" data-n="' +
        n +
        '"' +
        (done ? " disabled" : "") +
        ">" +
        (c.md ? md(o) : "<code>" + esc(o) + "</code>") +
        "</button>"
      );
    })
    .join("");
  return (
    '<div class="fc-card" aria-live="polite"><div class="meta"><span>Card ' +
    (FCS.seen + 1) +
    " of " +
    (FCS.seen + FCS.q.length) +
    " &middot; box " +
    (f.box + 1) +
    '</span><button type="button" data-act="open" data-id="' +
    esc(c.it.id) +
    '">' +
    esc(c.it.id + " " + c.it.t) +
    "</button></div>" +
    '<p class="q">' +
    (c.md ? md(c.q) : esc(c.q)) +
    "</p>" +
    (c.code ? "<pre><code>" + esc(c.code) + "</code></pre>" : "") +
    '<div class="qcopts">' +
    opts +
    "</div>" +
    (done
      ? '<p class="qcx ' +
        (ch === c.answer ? "ok" : "no") +
        '"><b>' +
        (ch === c.answer ? "Right." : "Not quite.") +
        "</b> " +
        (c.md ? md(c.explain) : esc(c.explain)) +
        "</p>"
      : "") +
    '<div class="fc-act">' +
    (done
      ? '<button type="button" class="btn primary" data-act="fcnext">' +
        (FCS.q.length > 1 ? "Next card" : "Finish") +
        "</button>"
      : "") +
    '<button type="button" class="btn" data-act="fcstop">End session</button></div></div>'
  );
}
function fcRefresh(focusSel) {
  var el = document.getElementById("fcpanel");
  if (!el) return;
  var w = document.createElement("div");
  w.innerHTML = fcPanel();
  el.replaceWith(w.firstChild);
  var mk = document.getElementById("mkpanel");
  if (mk) {
    var w2 = document.createElement("div");
    w2.innerHTML = mistakesPanel();
    mk.replaceWith(w2.firstChild);
  }
  if (focusSel) {
    var f = document.querySelector("#fcpanel " + focusSel);
    if (f) f.focus({ preventScroll: true });
  }
}
function mistakesData() {
  var last = {},
    cnt = {};
  (S.alog || []).forEach(function (a) {
    if (a[2] < a[3]) {
      last[a[1]] = a;
      cnt[a[1]] = (cnt[a[1]] || 0) + 1;
    } else {
      delete last[a[1]];
    }
  });
  var exs = Object.keys(last)
    .filter(function (eid) {
      return !S.ex[eid] && exInfo(eid);
    })
    .map(function (eid) {
      var a = last[eid];
      return { eid: eid, info: exInfo(eid), date: a[0], p: a[2], n: a[3], name: a[4], cnt: cnt[eid] };
    })
    .sort(function (x, y) {
      return x.date < y.date ? 1 : x.date > y.date ? -1 : 0;
    });
  S.fc = S.fc || {};
  var qs = [];
  ITEMS.forEach(function (i) {
    (CHECKS[i.id] || []).forEach(function (q, k) {
      var key = i.id + "|" + k,
        ch = S.qc[key];
      if (ch != null && ch !== q.answer && !((S.fc[key] || {}).box >= 2))
        qs.push({ key: key, it: i, q: q.q, yours: q.options[ch], right: q.options[q.answer] });
    });
    var d = DEEP[i.id];
    if (d && d.examples)
      d.examples.forEach(function (x, k) {
        var c = x.check,
          key = i.id + "|x" + k;
        if (!c) return;
        var ch = S.qc[key];
        if (ch != null && ch !== c.answer && !((S.fc[key] || {}).box >= 2))
          qs.push({ key: key, it: i, q: c.q, yours: c.options[ch], right: c.options[c.answer] });
      });
  });
  return { exs: exs, qs: qs };
}
function mkStrip(s) {
  return String(s || "").replace(/[`*_]/g, "");
}
function mistakesPanel() {
  var m = mistakesData();
  if (!m.exs.length && !m.qs.length)
    return '<section class="panel" id="mkpanel"><h2>Mistakes notebook</h2><p class="note">Exercises you have not passed yet and quick checks you got wrong collect here, so you can go back to them. Nothing here right now.</p></section>';
  function exRow(x) {
    return (
      '<li><span class="ic" aria-hidden="true">✗</span><span class="tx"><b>' +
      esc(x.info.e.t) +
      "</b><small>" +
      x.p +
      "/" +
      x.n +
      " tests passed" +
      (x.name ? " &middot; failing: <code>" + esc(x.name) + "</code>" : "") +
      " &middot; " +
      x.cnt +
      " failed run" +
      (x.cnt === 1 ? "" : "s") +
      '</small></span><button type="button" class="btn" data-act="open" data-id="' +
      esc(x.info.it.id) +
      '" aria-label="Open ' +
      esc(x.info.it.id) +
      " to retry " +
      esc(x.info.e.t) +
      '">Retry</button></li>'
    );
  }
  function qRow(x) {
    return (
      '<li><span class="ic q" aria-hidden="true">?</span><span class="tx"><b>' +
      esc(mkStrip(x.q)) +
      "</b><small>You said <code>" +
      esc(mkStrip(x.yours)) +
      "</code> &middot; answer <code>" +
      esc(mkStrip(x.right)) +
      '</code></small></span><button type="button" class="btn" data-act="open" data-id="' +
      esc(x.it.id) +
      '" aria-label="Open lesson ' +
      esc(x.it.id) +
      '">' +
      esc(x.it.id) +
      "</button></li>"
    );
  }
  function list(arr, fn, cap) {
    var a = arr.slice(0, cap).map(fn).join(""),
      b = arr.slice(cap).map(fn).join("");
    return (
      '<ul class="mk-list">' +
      a +
      "</ul>" +
      (b
        ? '<details class="mk-more"><summary>Show ' +
          (arr.length - cap) +
          ' more</summary><ul class="mk-list">' +
          b +
          "</ul></details>"
        : "")
    );
  }
  return (
    '<section class="panel" id="mkpanel"><h2>Mistakes notebook</h2><p class="note">What you have not got right yet. Exercises leave when they pass; quick checks leave once you get them right twice in flashcards.</p>' +
    (m.exs.length
      ? '<p class="mk-h">Exercises still failing (' + m.exs.length + ")</p>" + list(m.exs, exRow, 4)
      : "") +
    (m.qs.length
      ? '<p class="mk-h">Quick checks missed (' + m.qs.length + ")</p>" + list(m.qs, qRow, 4)
      : "") +
    "</section>"
  );
}
document.addEventListener("click", function (e) {
  var b = e.target.closest && e.target.closest('[data-act^="fc"]');
  if (!b) return;
  var a = b.dataset.act,
    t = today();
  S.fc = S.fc || {};
  if (a === "fcstart") {
    var pool =
      b.dataset.v === "all"
        ? fcAll().sort(function (x, y) {
            return fcState(x).due < fcState(y).due ? -1 : 1;
          })
        : fcDue();
    pool = pool
      .sort(function () {
        return Math.random() - 0.5;
      })
      .slice(0, 20);
    FCS = { q: pool, pick: null, seen: 0, right: 0 };
    fcRefresh(".qcopt");
  } else if (a === "fcpick" && FCS && FCS.q.length && FCS.pick == null) {
    var c = FCS.q[0],
      n = +b.dataset.n,
      f = fcState(c),
      ok = n === c.answer;
    FCS.pick = n;
    var box = ok ? Math.min(5, f.box + 1) : 0;
    S.fc[c.key] = { box: box, due: addDays(t, ok ? FC_INT[box] : 1), last: t };
    if (ok) FCS.right++;
    if (S.qc[c.key] == null) S.qc[c.key] = n;
    bump(1);
    save();
    fcRefresh('[data-act="fcnext"]');
  } else if (a === "fcnext" && FCS) {
    FCS.q.shift();
    FCS.seen++;
    FCS.pick = null;
    if (!FCS.q.length) FCS.fin = 1;
    fcRefresh(FCS.q.length ? ".qcopt" : null);
  } else if (a === "fcstop") {
    FCS = null;
    fcRefresh('[data-act="fcstart"]');
  }
});
/* LEARN:END */
/* ================= expanded lessons ================= */
var DEEP = (window.PYCC_CONTENT || {}).deep || {};
function md(t) {
  var codes = [];
  var s = esc(
    String(t).replace(/`([^`]+)`/g, function (_, c) {
      codes.push(c);
      return "\u0000" + (codes.length - 1) + "\u0000";
    }),
  );
  s = s.replace(/\*\*(.+?)\*\*/g, "<b>$1</b>");
  // eslint-disable-next-line no-control-regex -- NUL marks the code spans set aside above
  return s.replace(/\u0000(\d+)\u0000/g, function (_, n) {
    return "<code>" + esc(codes[+n]) + "</code>";
  });
}
function deepIntro(i) {
  var d = DEEP[i.id];
  if (!d) return "";
  return (
    '<section class="deep"><h4 class="lbl">The idea</h4>' +
    d.idea
      .map(function (p) {
        return "<p>" + md(p) + "</p>";
      })
      .join("") +
    (d.figures || [])
      .map(function (f) {
        return (
          '<figure class="fg" role="group" aria-label="' + esc(f.alt || "") + '">' + f.html + "</figure>"
        );
      })
      .join("") +
    (typeof ANIM !== "undefined" ? ANIM.html(i.id) : "") +
    (d.how && d.how.length
      ? '<h4 class="lbl">How it works</h4><ul class="how">' +
        d.how
          .map(function (h) {
            return "<li>" + md(h) + "</li>";
          })
          .join("") +
        "</ul>"
      : "") +
    "</section>"
  );
}
function deepExamples(i) {
  var d = DEEP[i.id];
  if (!d || !d.examples) return "";
  return d.examples
    .map(function (x, k) {
      var key = i.id + "|x" + k,
        c = x.check,
        hid = !!(c && c.kind !== "concept" && S.qc[key] == null && !S.qcOut[key]),
        lbl = x.label || (x.sample ? "Sample output" : "Output");
      var out = x.output
        ? hid
          ? '<div class="out hidout"><h4 style="margin-bottom:4px">' +
            lbl +
            '</h4><p class="note">Hidden until you answer the quick check below. <button type="button" class="linkbtn" data-act="dxout" data-id="' +
            esc(key) +
            '">Show it now</button></p></div>'
          : '<div class="out"><h4 style="margin-bottom:4px">' +
            lbl +
            "</h4><pre>" +
            esc(x.output) +
            "</pre></div>"
        : "";
      var note = x.note && !hid ? '<p class="note">' + md(x.note) + "</p>" : "";
      return (
        '<section class="eg"><h4>Worked example ' +
        (k + 2) +
        "</h4>" +
        (x.title ? '<p class="egt">' + esc(x.title) + "</p>" : "") +
        codeBlock(x.code, x.lang, "dx|" + i.id + "|" + k, x.lang) +
        (x.lang === "rust"
          ? '<div class="row"><a class="btn small" href="' +
            esc(playUrl(x.code)) +
            '" target="_blank" rel="noopener">Open in Rust Playground</a></div>'
          : "") +
        (hid ? tryLocked("dx|" + i.id + "|" + k, x) : tryBlock("dx|" + i.id + "|" + k, x)) +
        out +
        (c && c.kind !== "concept" ? dxCheck(key, c) + note : note + (c ? dxCheck(key, c) : "")) +
        "</section>"
      );
    })
    .join("");
}
function dxCheck(key, c) {
  var ch = S.qc[key],
    done = ch != null;
  var opts = c.options
    .map(function (o, n) {
      var cls = done ? (n === c.answer ? " right" : n === ch ? " wrong" : "") : "";
      return (
        '<button type="button" class="qcopt dxopt' +
        cls +
        '" data-act="qc" data-id="' +
        esc(key) +
        '" data-n="' +
        n +
        '"' +
        (done ? " disabled" : "") +
        ">" +
        md(o) +
        "</button>"
      );
    })
    .join("");
  return (
    '<div class="qc dxqc"><h4 class="lbl">Quick check</h4><div class="qcq"><p>' +
    md(c.q) +
    '</p><div class="qcopts">' +
    opts +
    "</div>" +
    (done
      ? '<p class="qcx ' +
        (ch === c.answer ? "ok" : "no") +
        '"><b>' +
        (ch === c.answer ? "Right." : "Not quite.") +
        "</b> " +
        md(c.explain) +
        "</p>"
      : "") +
    "</div></div>"
  );
}
function deepOutro(i) {
  var d = DEEP[i.id];
  if (!d) return "";
  return (
    (d.mistakes && d.mistakes.length
      ? '<section class="deep traps"><h4 class="lbl">Common mistakes</h4><ul>' +
        d.mistakes
          .map(function (m) {
            return "<li>" + md(m) + "</li>";
          })
          .join("") +
        "</ul></section>"
      : "") +
    (d.keys && d.keys.length
      ? '<section class="keys"><h4 class="lbl">Key points</h4><ul>' +
        d.keys
          .map(function (k) {
            return "<li>" + md(k) + "</li>";
          })
          .join("") +
        "</ul></section>"
      : "")
  );
}
