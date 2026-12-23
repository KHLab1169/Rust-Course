/* Offering the next hint after a few failed submits in a row, right under the result, where a learner
   who is stuck is looking. Part of the app's shared scope: course.json sets the order. */
var HINT_AFTER_FAILS = 3;
// exercise id: submits that didn't pass since the last hint, in this visit
var failsInARow = {};
// Not the learner's code: the grader itself couldn't run.
var GRADER_PROBLEM =
  /^(Python couldn't start|The local grader didn't answer|Rust isn't installed|the course server)/;

// Count a submit once its result is in. True if the offer now shows and the lesson needs drawing again.
function countSubmit(eid) {
  var r = RUNOUT[eid];
  if (!r) return false;
  var failed = r.tests
    ? r.tests.some(function (t) {
        return !t.ok;
      })
    : !!r.err && !GRADER_PROBLEM.test(r.err);
  if (failed) failsInARow[eid] = (failsInARow[eid] || 0) + 1;
  else if (r.tests) delete failsInARow[eid];
  return failed && failsInARow[eid] >= HINT_AFTER_FAILS;
}
// The offer under the submit result, or "" when there is nothing to offer. Practice modes and reviews
// have no hints, so they have no offers either.
function hintOffer(e) {
  var r = RUNOUT[e.id];
  if (!r || r.busy || !(failsInARow[e.id] >= HINT_AFTER_FAILS) || practiceMode(e.id) || REVIEW[e.id])
    return "";
  var info = exInfo(e.id),
    hints = (info && info.c && info.c.hints) || [],
    opened = Math.min(PROGRESS.hint[e.id] || 0, hints.length);
  var act, label;
  if (opened < hints.length) {
    act = "hint";
    label = "Show hint " + (opened + 1) + " of " + hints.length;
  } else if (info && info.c && info.c.solution && !(PROGRESS.skel && PROGRESS.skel[e.id] != null)) {
    act = "skel";
    label = "Show the shape of the answer";
  } else return "";
  return (
    '<div class="hint-offer"><p><b>' +
    failsInARow[e.id] +
    " submits without a pass.</b> " +
    (act === "hint"
      ? "The next hint may get you moving again."
      : "You have seen all the hints. The shape of the answer gives you an outline to fill in.") +
    ' It doesn\'t change your grade.</p><button type="button" class="btn small" data-act="' +
    act +
    '" data-id="' +
    esc(e.id) +
    '" data-from="offer">' +
    label +
    "</button></div>"
  );
}

var _hintOfferRun = doRun;
doRun = function (eid, mode) {
  var counts = mode === "check" && !practiceMode(eid) && !REVIEW[eid];
  var run = _hintOfferRun(eid, mode);
  if (counts)
    Promise.resolve(run).then(function () {
      var info = exInfo(eid);
      if (countSubmit(eid) && info) refreshItem(info.it.id);
    });
  return run;
};
// Before the click handler that opens the hint and redraws, so that the offer is gone by then.
document.addEventListener(
  "click",
  function (ev) {
    var b = ev.target.closest && ev.target.closest('[data-act="hint"],[data-act="skel"]');
    if (!b) return;
    var eid = b.dataset.id;
    delete failsInARow[eid];
    if (!b.dataset.from) return;
    // The hint opens above the editor, away from the button: take the learner there.
    var act = b.dataset.act;
    setTimeout(function () {
      var box = document.querySelector('[data-ed="' + eid + '"]'),
        item = box && box.closest("li"),
        shown = item && item.querySelector(act === "hint" ? ".hints li:last-child" : ".skel");
      if (!shown) return;
      shown.setAttribute("tabindex", "-1");
      shown.focus({ preventScroll: true });
      shown.scrollIntoView({ block: "center" });
    }, 0);
  },
  true,
);
