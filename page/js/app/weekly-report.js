/* Every graded check of an exercise is logged as an attempt; the weekly report is built from that log.
   Part of the app's shared scope: course.json sets the order. */
/* ---------- attempts and weekly report ---------- */
function logAttempt(eid, tests) {
  var p = tests.filter(function (x) {
      return x.ok;
    }).length,
    f = tests.find(function (x) {
      return !x.ok;
    });
  PROGRESS.alog.push([today(), eid, p, tests.length, f ? String(f.name).slice(0, 80) : ""]);
  if (PROGRESS.alog.length > 600) PROGRESS.alog = PROGRESS.alog.slice(-600);
}
function weekStats(from, to) {
  function inR(d) {
    return d >= from && d <= to;
  }
  var lessons = Object.keys(PROGRESS.done).filter(function (k) {
    return inR(PROGRESS.done[k]);
  });
  var exs = Object.keys(PROGRESS.ex).filter(function (k) {
    return inR(PROGRESS.ex[k]);
  });
  var att = PROGRESS.alog.filter(function (a) {
    return inR(a[0]);
  });
  var first = {},
    fails = {},
    lastFail = {};
  PROGRESS.alog.forEach(function (a) {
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
  var due = dueReviews().length + xrDue().length;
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
