/* The study plan: sessions planned on the learner's chosen days, the schedule editor and plan
   panel, and the calendar file (.ics) with reminders. Part of the app's shared scope: course.json
   sets the order. */
function firstStudyDate() {
  var d = PROGRESS.startDate > today() ? PROGRESS.startDate : today();
  for (var i = 0; i < 14; i++) {
    if (PROGRESS.days.includes(parse(d).getDay())) return d;
    d = addDays(d, 1);
  }
  return null;
}
function fmtLocal(dt) {
  return (
    dt.getFullYear() +
    twoDigits(dt.getMonth() + 1) +
    twoDigits(dt.getDate()) +
    "T" +
    twoDigits(dt.getHours()) +
    twoDigits(dt.getMinutes()) +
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
  var hm = PROGRESS.time.split(":").map(Number),
    a = parse(first);
  a.setHours(hm[0], hm[1], 0, 0);
  var b = new Date(a.getTime());
  b.setMinutes(b.getMinutes() + PROGRESS.minutes);
  var byday = DAYS_ORDER.filter(function (d) {
    return PROGRESS.days.includes(d);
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
    if (!PROGRESS.done[i.id]) {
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
        !(PROGRESS.quiz && PROGRESS.quiz[m.id])
      )
        q.push({ quiz: m, rem: 15, started: false });
      if (c && !c.studio) {
        var mi = c.mods.indexOf(m.id),
          half = Math.ceil(c.mods.length / 2) - 1;
        if (mi === half && c.mods.length > 1 && !(PROGRESS.exam && PROGRESS.exam[c.code + "-mid"])) {
          var dm = examDef(c, "mid");
          if (dm.pool.length) q.push({ exam: c, which: "mid", rem: dm.minutes, started: false });
        }
        if (mi === c.mods.length - 1 && !(PROGRESS.exam && PROGRESS.exam[c.code + "-final"])) {
          var df = examDef(c, "final");
          if (df.pool.length) q.push({ exam: c, which: "final", rem: df.minutes, started: false });
        }
      }
    }
  });
  var revs = Object.keys(PROGRESS.rev)
    .map(function (id) {
      return {
        id: id,
        due: PROGRESS.rev[id].due,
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
    d = PROGRESS.startDate > t ? PROGRESS.startDate : t;
  for (var k = 0; k < 60 && out.length < n; k++, d = addDays(d, 1)) {
    if (!PROGRESS.days.includes(parse(d).getDay())) continue;
    var cap = PROGRESS.minutes,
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
    out.push({ date: d, rows: rows, used: PROGRESS.minutes - cap });
    if (!q.length && !rows.length) break;
  }
  return out;
}
function dayLabel(d) {
  var t = today();
  return d === t ? "Today" : d === addDays(t, 1) ? "Tomorrow" : fmtDate(d);
}
var PLAN_KIND_LABELS = {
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
      (PROGRESS.days.includes(d) ? "true" : "false") +
      '">' +
      DAYS_SHORT[d] +
      "</button>"
    );
  }).join("");
  var st = stats(),
    perWeek = PROGRESS.days.length * PROGRESS.minutes,
    weeks = perWeek ? Math.ceil((st.totalMin - st.doneMin) / perWeek) : 0,
    first = firstStudyDate();
  var cal;
  if (!first) cal = '<p class="note">Pick at least one study day to create a calendar reminder.</p>';
  else if (FILE_SAVER)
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
    esc(PROGRESS.time) +
    '"></div>' +
    '<div class="field"><label for="set-min">Minutes per session</label><input type="number" id="set-min" min="15" max="480" step="15" value="' +
    PROGRESS.minutes +
    '"></div>' +
    '<div class="field"><label for="set-start">Plan starts</label><input type="date" id="set-start" value="' +
    esc(PROGRESS.startDate) +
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
  var sessions = PROGRESS.days.length ? planSessions(5) : [];
  var daysTxt = DAYS_ORDER.filter(function (d) {
    return PROGRESS.days.includes(d);
  })
    .map(function (d) {
      return DAYS_SHORT[d];
    })
    .join(", ");
  var list;
  if (!PROGRESS.days.length) list = '<p class="muted">Choose your study days to get a plan.</p>';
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
            esc(PROGRESS.time) +
            " &middot; " +
            x.used +
            " of " +
            PROGRESS.minutes +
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
                  (PLAN_KIND_LABELS[r.kind]
                    ? '<span class="pk ' + r.kind + '">' + PLAN_KIND_LABELS[r.kind] + "</span>"
                    : "") +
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
    (PROGRESS.days.length
      ? esc(daysTxt) +
        " at " +
        esc(PROGRESS.time) +
        ", " +
        PROGRESS.minutes +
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
