/* Exercise reviews: spaced repetition for single exercises, beside the lesson reviews.
   An autograded exercise joins the schedule when it was hard the first time: a hint was opened, the
   model answer was shown, or at least XR_HARD_FAILS runs failed before it passed. The learner can
   also add any finished autograded exercise themselves. A review is the existing review mode
   (startReview: the starter code, no hints, no solution); passing it moves the exercise up a stage,
   stopping it starts the ladder again. After the last stage the exercise leaves the schedule.
   The schedule is PROGRESS.xr (exercise id: stage and due date). Files saved before it existed
   simply have no exercise reviews; older copies of the course keep the field untouched. */
var XR_INT = [2, 6, 14, 35];
var XR_HARD_FAILS = 3;
var XR_SHOWN = 6;

function xrGraded(eid) {
  var g = GRADE[eid];
  return !!(g && !g.partial);
}
function xrFails(eid) {
  return (PROGRESS.alog || []).filter(function (a) {
    return a[1] === eid && a[2] < a[3];
  }).length;
}
function xrWasHard(eid) {
  return !!((PROGRESS.hint[eid] || 0) > 0 || PROGRESS.peek[eid] || xrFails(eid) >= XR_HARD_FAILS);
}
function xrSchedule(eid, stage) {
  PROGRESS.xr = PROGRESS.xr || {};
  PROGRESS.xr[eid] = { stage: stage, due: addDays(today(), XR_INT[Math.min(stage, XR_INT.length - 1)]) };
}
/* Called by the editor when every test passes. */
function xrPassed(eid) {
  if (REVIEW[eid] || !xrGraded(eid) || (PROGRESS.xr && PROGRESS.xr[eid])) return;
  if (xrWasHard(eid)) {
    xrSchedule(eid, 0);
    toast("All tests passed. This one was hard, so it's on your review list in " + XR_INT[0] + " days.");
  }
}
function xrDueOn(eid, day) {
  var r = PROGRESS.xr && PROGRESS.xr[eid];
  return !!(r && r.due <= day && exInfo(eid) && xrGraded(eid));
}
function xrDue() {
  var t = today(),
    xr = PROGRESS.xr || {};
  return Object.keys(xr)
    .filter(function (eid) {
      return xrDueOn(eid, t);
    })
    .sort(function (a, b) {
      return xr[a].due < xr[b].due ? -1 : xr[a].due > xr[b].due ? 1 : a < b ? -1 : 1;
    });
}
function xrAddBtn(e) {
  if (!xrGraded(e.id) || !PROGRESS.ex[e.id] || REVIEW[e.id]) return "";
  var on = PROGRESS.xr && PROGRESS.xr[e.id];
  return on
    ? '<p class="note xr-on">On your review list: due ' +
        esc(fmtDateLong(on.due)) +
        '. <button type="button" class="linkbtn" data-act="xrdrop" data-id="' +
        esc(e.id) +
        '">Take it off</button></p>'
    : '<p class="note"><button type="button" class="linkbtn" data-act="xradd" data-id="' +
        esc(e.id) +
        '">Review this exercise later</button></p>';
}
function xrPanel() {
  var due = xrDue(),
    t = today();
  if (!due.length && !Object.keys(PROGRESS.xr || {}).length) return "";
  var rows = due
    .slice(0, XR_SHOWN)
    .map(function (eid) {
      var info = exInfo(eid),
        r = PROGRESS.xr[eid],
        late = diffDays(t, r.due);
      return (
        "<li><div><b>" +
        esc(info.e.t) +
        '</b><br><span class="muted">' +
        esc(info.it.id + " " + info.it.t) +
        " &middot; review " +
        (r.stage + 1) +
        " of " +
        XR_INT.length +
        "</span>" +
        (late > 0
          ? '<br><span class="late">' + late + (late === 1 ? " day" : " days") + " overdue</span>"
          : "") +
        '</div><div class="row"><button class="btn small primary" data-act="revstart" data-id="' +
        esc(eid) +
        '">Redo with tests</button><button class="btn small" data-act="xrlater" data-id="' +
        esc(eid) +
        '">Tomorrow</button></div></li>'
      );
    })
    .join("");
  var more =
    due.length > XR_SHOWN ? '<p class="note">And ' + (due.length - XR_SHOWN) + " more after these.</p>" : "";
  var waiting = Object.keys(PROGRESS.xr || {}).length - due.length;
  return (
    '<section class="panel" id="xreviews"><h2>Exercises to redo</h2>' +
    (due.length
      ? '<ul class="revs">' + rows + "</ul>" + more
      : '<p class="note" style="margin-top:8px">No exercises to redo today.</p>') +
    (waiting > 0
      ? '<p class="note">' +
        waiting +
        (waiting === 1 ? " exercise is" : " exercises are") +
        " waiting for a later day.</p>"
      : "") +
    "</section>"
  );
}

/* Passing a review moves the exercise up; giving up starts its ladder again. */
var _xrFinishReview = finishReview;
finishReview = function (eid) {
  var scheduled = PROGRESS.xr && PROGRESS.xr[eid];
  if (scheduled && REVIEW[eid]) {
    var next = scheduled.stage + 1;
    if (next >= XR_INT.length) {
      delete PROGRESS.xr[eid];
      toast("Review passed. That exercise is learned: it leaves your review list.");
    } else {
      xrSchedule(eid, next);
      toast("Review passed. Next time in " + XR_INT[next] + " days.");
    }
    save();
  }
  _xrFinishReview(eid);
};
var _xrStopReview = stopReview;
stopReview = function (eid, restore) {
  if (PROGRESS.xr && PROGRESS.xr[eid] && REVIEW[eid]) {
    xrSchedule(eid, 0);
    save();
  }
  _xrStopReview(eid, restore);
};

document.addEventListener("click", function (ev) {
  var b = ev.target.closest && ev.target.closest("[data-act]");
  if (!b) return;
  var a = b.dataset.act,
    eid = b.dataset.id;
  if (a !== "xradd" && a !== "xrdrop" && a !== "xrlater") return;
  PROGRESS.xr = PROGRESS.xr || {};
  if (a === "xradd") {
    xrSchedule(eid, 0);
    toast("Added: you'll redo it in " + XR_INT[0] + " days.");
  } else if (a === "xrdrop") {
    delete PROGRESS.xr[eid];
    toast("Taken off your review list.");
  } else if (PROGRESS.xr[eid]) {
    PROGRESS.xr[eid].due = addDays(today(), 1);
  }
  save();
  render();
});

/* A finished autograded exercise offers "Review this exercise later" under its help. */
var _xrExHelp = exHelp;
exHelp = function (i, e) {
  return _xrExHelp(i, e) + xrAddBtn(e);
};
