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
