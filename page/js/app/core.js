/* The app's core, which every later file builds on: the course data, small helpers, the saved
   progress (PROGRESS, and cleanState(), which checks progress read from outside), and values
   derived from it: points, streaks, the plan's projection, reviews due. The other parts of the app follow
   in the order course.json lists them; they all share one scope. */

/* Course data lives in JSON blocks the build puts in the page (page/data/*.json). */
function courseData(name) {
  return JSON.parse(document.getElementById("course-" + name).textContent);
}
var CONTENT = window.PYCC_CONTENT || {};
var LESSON_CONTENT = CONTENT.lessons || {},
  RECAP = CONTENT.recaps || {};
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
function lessonContent(id) {
  return LESSON_CONTENT[id] || null;
}
function exerciseContent(lid, eid) {
  var l = LESSON_CONTENT[lid];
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
    c = lessonContent(p[1]);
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
  c = exerciseContent(p[1], p[2]);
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
var TRACK1_MODULES = courseData("track1");
TRACK1_MODULES.forEach(function (m) {
  m.track = "F";
});
var TRACK2_MODULES = courseData("track2");
TRACK2_MODULES.forEach(function (m) {
  m.track = "A";
});
var TRACK3_MODULES = courseData("track3");
TRACK3_MODULES.forEach(function (m) {
  m.track = "P";
});
TRACK1_MODULES = TRACK1_MODULES.concat(TRACK2_MODULES, TRACK3_MODULES);
TRACK1_MODULES.forEach(function (m) {
  m.items.forEach(function (i) {
    i.mod = m;
  });
});
var ITEMS = [].concat.apply(
  [],
  TRACK1_MODULES.map(function (m) {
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
  var p = PROGRESS.path || "FAP";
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
    return !PROGRESS.done[i.id];
  });
}
// Where Continue goes: the unfinished lesson the learner was last in, or once that is done the next one
// after it. Without either, the first unfinished lesson of the study path.
function resumeItem() {
  var last = ITEMS.find(function (i) {
    return i.id === PROGRESS.last;
  });
  if (!last) return nextItem();
  if (!PROGRESS.done[last.id]) return last;
  var path = pathItems(),
    at = path.indexOf(last);
  return (
    (at >= 0 &&
      path.slice(at + 1).find(function (i) {
        return !PROGRESS.done[i.id];
      })) ||
    nextItem()
  );
}
// Remember the lesson the learner is in. Finished ones don't count: looking something up, or doing a
// review, shouldn't move Continue back there.
function rememberLesson(id) {
  if (PROGRESS.last === id || PROGRESS.done[id]) return;
  if (
    !ITEMS.some(function (i) {
      return i.id === id;
    })
  )
    return;
  PROGRESS.last = id;
  save();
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
function twoDigits(n) {
  return String(n).padStart(2, "0");
}
function isoDate(d) {
  return d.getFullYear() + "-" + twoDigits(d.getMonth() + 1) + "-" + twoDigits(d.getDate());
}
function parse(s) {
  var p = s.split("-").map(Number);
  return new Date(p[0], p[1] - 1, p[2]);
}
function addDays(s, n) {
  var d = parse(s);
  d.setDate(d.getDate() + n);
  return isoDate(d);
}
function today() {
  return isoDate(new Date());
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
var DAY_NAMES = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];
var DAYS_ORDER = [1, 2, 3, 4, 5, 6, 0];
var DAYS_SHORT = { 0: "Sun", 1: "Mon", 2: "Tue", 3: "Wed", 4: "Thu", 5: "Fri", 6: "Sat" };
var ICS_DAY = { 0: "SU", 1: "MO", 2: "TU", 3: "WE", 4: "TH", 5: "FR", 6: "SA" };

/* ---------- state ---------- */
var KEY = "rscc.v1";
// A new learner's progress. STATE_FIELDS (below) says what each field holds.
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
    xr: {},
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
// Every field of the saved progress, with the check that cleans it when progress is read from
// outside (cleanState()). The short names are part of the saved format, so they stay.
var STATE_FIELDS = {
  // The study schedule: the first day, the weekdays (0 = Sunday), minutes a session, reminder time.
  startDate: stateDate,
  days: stateList(stateNum(0, 6), 7),
  minutes: stateNum(1, 1440),
  time: stateText(/^\d{2}:\d{2}$/, 5),
  // lesson id: the date it was marked done
  done: stateMap(stateDate),
  // exercise id: the date it was finished (all tests passed, or marked done)
  ex: stateMap(stateDate),
  // exercise id: the date the model answer was shown
  peek: stateMap(stateDate),
  // exercise id: the date the learner's own tests passed (write-the-tests practice)
  wt: stateMap(stateDate),
  // exercise id: the date the planted bug was found (find-the-bug practice)
  dbg: stateMap(stateDate),
  // lesson id: the learner's own notes
  notes: stateMap(stateText(null, 100000)),
  // exercise id: the tests the learner wrote
  wtc: stateMap(stateText(null, 200000)),
  // date: how much was finished that day (countActivity())
  log: stateMap(stateCount),
  // exercise id: how many hints were opened
  hint: stateMap(stateCount),
  // exercise id: how far the code skeleton has been opened
  skel: stateMap(stateCount),
  // "lesson id|question number": the option chosen in a quick check
  qc: stateMap(stateCount),
  // lesson id: 1 once the expected output was shown before predicting it
  qcOut: stateMap(stateCount),
  // exercise id: the checklist items ticked
  chk: stateMap(stateList(stateCount, 1000)),
  // lesson id: its spaced-review stage and next due date
  rev: stateMap(stateRecord({ stage: stateNum(0, 100), due: stateDate }, ["stage", "due"])),
  // exercise id: its own spaced-review stage and next due date (exercise-review.js)
  xr: stateMap(stateRecord({ stage: stateNum(0, 100), due: stateDate }, ["stage", "due"])),
  // "lesson id|question": the flashcard's box (Leitner) and dates
  fc: stateMap(stateRecord({ box: stateNum(0, 100), due: stateDate, last: stateDate }, ["box"])),
  // exercise id: tests passed (best), tests in all, date
  auto: stateMap(stateRecord({ p: stateCount, t: stateCount, at: stateDate }, ["p", "t"])),
  // exercise id: the TA's review score, best and last
  ta: stateMap(stateRecord({ score: statePct, last: statePct, at: stateDate }, ["score"])),
  // quiz question id: the date it was last missed (flashcards.js)
  qm: stateMap(stateDate),
  // module id: quiz score, best and last, and attempts
  quiz: stateMap(stateRecord({ best: statePct, last: statePct, n: stateCount, at: stateDate }, ["best"])),
  // exam id: score, best and last, attempts, and time taken
  exam: stateMap(
    stateRecord({ best: statePct, last: statePct, n: stateCount, at: stateDate, secs: stateCount }, ["best"]),
  ),
  // attempts, last 600: [date, exercise id, tests passed, tests in all, first failing test's name]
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
  // interview practice, last 20: date, questions, answered well, minutes
  ivlog: stateList(stateRecord({ d: stateDate, n: stateCount, p: stateCount, m: stateCount }, ["d"]), 20),
  // the tracks in the study plan, by letter: F, A and P (Track 1, 2 and 3)
  path: stateText(/^[A-Z]{1,4}$/, 4),
  // the unfinished lesson the learner was last in (rememberLesson())
  last: stateText(/^[\w.]+$/, 20),
  // the track the curriculum shows
  track: stateText(/^[A-Z]$/, 1),
  // the track the map shows
  mapTrack: stateText(/^[A-Z]$/, 1),
  // lessons a week the map's goal asks for
  wgoal: stateNum(1, 30),
  // the curriculum's difficulty filter: 0 for all, or a level
  lvf: stateNum(0, 10),
  // 1 once the TA turned out to be switched off for this account
  taOff: stateNum(0, 1),
  // when this progress was last saved (milliseconds): the newer copy wins
  ts: stateNum(0, 1e15),
  // when progress was erased: code drafts saved before then are ignored
  codeResetAt: stateNum(0, 1e15),
  // the date progress from the first version was brought in
  migA: stateDate,
  // 1 once the plan was moved from tracks FA to FAP
  migP: stateNum(0, 1),
};
// Exercises that got a new number when they moved to another lesson: {old id: new id}. Progress saved
// under the old number (in this browser, a file or the account) is read as the new one's.
var RENUMBERED = { "1.1c": "1.2d", "2.2c": "3.2d", "8.1b": "8.3d", "17.2c": "17.4d" };
function renumberKeys(map) {
  Object.keys(RENUMBERED).forEach(function (oldId) {
    if (!(oldId in map)) return;
    if (!(RENUMBERED[oldId] in map)) map[RENUMBERED[oldId]] = map[oldId];
    delete map[oldId];
  });
  return map;
}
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
  // Lessons, quizzes and dates never share an exercise's id, so every map can be renumbered the same way.
  Object.keys(STATE_FIELDS).forEach(function (k) {
    if (out[k] && typeof out[k] === "object" && !Array.isArray(out[k])) renumberKeys(out[k]);
  });
  out.alog.forEach(function (attempt) {
    attempt[1] = RENUMBERED[attempt[1]] || attempt[1];
  });
  return out;
}
// Code drafts: {exercise id: code}.
function cleanCode(raw) {
  return renumberKeys(stateMap(stateText(null, 200000))(raw) || {});
}

var PROGRESS = defaults();
try {
  var savedProgressText = localStorage.getItem(KEY);
  if (savedProgressText) {
    PROGRESS = cleanState(JSON.parse(savedProgressText));
  } else {
    // New curriculum: start fresh but keep the schedule chosen in the first version
    var firstVersionText = localStorage.getItem("pycc.v1");
    if (firstVersionText) {
      var firstVersion = JSON.parse(firstVersionText);
      ["days", "time", "minutes"].forEach(function (k) {
        if (firstVersion[k] != null) PROGRESS[k] = firstVersion[k];
      });
    }
  }
  // Bring back progress from the first version (now Track 2, ids prefixed with A)
  if (PROGRESS.path === "FA" && !PROGRESS.migP) {
    PROGRESS.path = "FAP";
  }
  PROGRESS.migP = 1;
  if (!PROGRESS.migA) {
    var v1 = localStorage.getItem("pycc.v1");
    if (v1 && migrateV1(JSON.parse(v1))) localStorage.setItem(KEY, JSON.stringify(PROGRESS));
  }
} catch (e) {}
function migrateV1(o) {
  if (!o || PROGRESS.migA) return false;
  var any = false;
  ["done", "ex", "notes", "hint", "peek", "rev"].forEach(function (k) {
    Object.keys(o[k] || {}).forEach(function (id) {
      if (!PROGRESS[k]["A" + id]) {
        PROGRESS[k]["A" + id] = o[k][id];
        any = true;
      }
    });
  });
  if (any)
    Object.keys(o.log || {}).forEach(function (d) {
      PROGRESS.log[d] = (PROGRESS.log[d] || 0) + o.log[d];
    });
  PROGRESS.migA = today();
  return true;
}
// Saving to the learner's account, when the page runs where one is offered (initCloud() fills this
// in; offline, doc stays null and nothing here is used).
var CLOUD = {
  doc: null, // the account's copy of PROGRESS
  db: null, // the account's storage, where code drafts go too (drafts.js)
  userId: null,
  // Saves come quickly while the learner works, so save() waits for a pause (saveTimer) and
  // pushToCloud() sends one copy at a time: a save that arrives while one is on its way sets
  // pushAgain, so the latest progress is always the last one sent.
  pushing: false,
  pushAgain: false,
  saveTimer: null,
};
var FILE_SAVER = null;
// Curriculum items shown open. (Named openItems: a global called open replaced the browser's window.open.)
var openItems = new Set();
function showResumeLesson() {
  var item = resumeItem();
  if (!item) return;
  openItems.add(item.id);
  openItems.add(item.mod.id);
  PROGRESS.track = item.mod.track;
}
showResumeLesson();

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
  PROGRESS.ts = Date.now();
  try {
    localStorage.setItem(KEY, JSON.stringify(PROGRESS));
  } catch (e) {}
  if (typeof DISK !== "undefined" && DISK) diskSoon();
  if (CLOUD.doc) {
    setSync("syncing");
    clearTimeout(CLOUD.saveTimer);
    CLOUD.saveTimer = setTimeout(pushToCloud, 700);
  }
}
async function pushToCloud() {
  if (!CLOUD.doc) return;
  if (CLOUD.pushing) {
    CLOUD.pushAgain = true;
    return;
  }
  CLOUD.pushing = true;
  try {
    do {
      CLOUD.pushAgain = false;
      await CLOUD.doc.set(JSON.parse(JSON.stringify(PROGRESS)));
    } while (CLOUD.pushAgain);
    setSync("cloud");
  } catch (e) {
    setSync("error");
  }
  CLOUD.pushing = false;
}
function countActivity(n) {
  var t = today();
  PROGRESS.log[t] = Math.max(0, (PROGRESS.log[t] || 0) + n);
  if (!PROGRESS.log[t]) delete PROGRESS.log[t];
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
    return PROGRESS.ex[e.id];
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
        a = PROGRESS.auto && PROGRESS.auto[e.id];
      tot += n;
      got += PROGRESS.ex[e.id] ? n : Math.min(n, a ? a.p : 0);
    } else {
      tot += 2;
      got += PROGRESS.ex[e.id] ? 2 : 0;
    }
  });
  (CHECKS[i.id] || []).forEach(function (q, k) {
    tot += 1;
    if (PROGRESS.qc[i.id + "|" + k] === q.answer) got += 1;
  });
  var d = DEEP[i.id];
  if (d && d.examples)
    d.examples.forEach(function (x, k) {
      if (x.check) {
        tot += 1;
        if (PROGRESS.qc[i.id + "|x" + k] === x.check.answer) got += 1;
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
    return PROGRESS.done[i.id];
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
    if (PROGRESS.log[d]) {
      n++;
    } else if (!PROGRESS.days.includes(parse(d).getDay())) {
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
  for (var d = PROGRESS.startDate; d < t && n < 3000; d = addDays(d, 1)) {
    if (PROGRESS.days.includes(parse(d).getDay())) n++;
  }
  return n;
}
function projection() {
  var st = stats(),
    rem = st.totalMin - st.doneMin;
  if (rem <= 0 || !PROGRESS.days.length || !PROGRESS.minutes) return null;
  var sessions = Math.ceil(rem / PROGRESS.minutes),
    d = PROGRESS.startDate > today() ? PROGRESS.startDate : today(),
    n = 0;
  for (var i = 0; i < 6000; i++) {
    if (PROGRESS.days.includes(parse(d).getDay())) {
      n++;
      if (n >= sessions) return d;
    }
    d = addDays(d, 1);
  }
  return null;
}
function sessionsAhead() {
  if (PROGRESS.startDate > today()) return 0;
  return (stats().doneMin - plannedSessions() * PROGRESS.minutes) / PROGRESS.minutes;
}
function dueReviews() {
  var t = today();
  return Object.keys(PROGRESS.rev)
    .map(function (id) {
      return { id: id, r: PROGRESS.rev[id] };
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
    if (PROGRESS.days.includes(parse(d).getDay())) return d;
  }
  return null;
}
function reminders() {
  var out = [],
    t = today(),
    now = new Date(),
    isStudy = PROGRESS.days.includes(now.getDay()),
    acts = PROGRESS.log[t] || 0;
  var hm = PROGRESS.time.split(":").map(Number),
    start = new Date(now.getFullYear(), now.getMonth(), now.getDate(), hm[0], hm[1]);
  var streak = calcStreak(),
    next = resumeItem();
  if (!next) {
    out.push({
      k: "good",
      h: "Path complete",
      p:
        PROGRESS.path === "F"
          ? "Track 1 is finished. Switch your study path to Track 2 for the advanced material."
          : "Every lesson and project on your path is ticked off. Keep your reviews going and start your next project.",
    });
  } else if (t < PROGRESS.startDate) {
    out.push({
      k: "info",
      h: "Your plan starts " + fmtDate(PROGRESS.startDate),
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
        h: "Session today at " + PROGRESS.time,
        p: PROGRESS.minutes + " min planned. Next up: " + next.id + " " + next.t + ".",
        a: { label: "Open next lesson", act: "open", id: next.id },
      });
    } else {
      out.push({
        k: "warn",
        h: "Your " + PROGRESS.time + " session time has passed",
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
        ? "Next session " + fmtDate(ns) + " at " + PROGRESS.time + "."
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
  if (next && t >= PROGRESS.startDate && ahead <= -2) {
    out.push({
      k: "warn",
      h: "Behind plan by about " + Math.round(-ahead) + " sessions",
      p: "Add a study day or raise minutes per session. The projected finish already reflects where you are.",
      a: { label: "Adjust schedule", act: "sched" },
    });
  }
  return out;
}
