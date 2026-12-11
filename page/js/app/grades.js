/* The Grades view: course grades year by year with the overall average, and the exam screen
   while an exam is in progress. Part of the app's shared scope: course.json sets the order. */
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
                rec = PROGRESS.exam && PROGRESS.exam[d.key];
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
