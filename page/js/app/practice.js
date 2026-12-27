/* Practice in an exercise's editor (Find the bug, Write the tests, Interview): the editor shows
   other code for a while, and the learner's own code must survive that. So practice code is never
   saved as the draft (CODE): it is kept here, and a reload simply brings the learner's own code back.
   Part of the app's shared scope: course.json sets the order. */
/* ================= practice code ================= */
// Exercise id -> { mode: "bug" | "tests" | "interview", code: what the editor holds }.
var PRACTICE = {};
function practiceMode(eid) {
  return PRACTICE[eid] ? PRACTICE[eid].mode : "";
}
// What the editor should show: the practice code, or the learner's draft (undefined if there is none).
function editorCode(eid) {
  return PRACTICE[eid] ? PRACTICE[eid].code : CODE[eid];
}
// Save what the editor holds, to the place it belongs.
function editorSave(eid, val) {
  var practice = PRACTICE[eid];
  if (!practice) {
    codeSave(eid, val);
    return;
  }
  practice.code = val;
  // Tests the learner writes are their own work too: kept in the progress, for the next visit.
  if (practice.mode === "tests") {
    PROGRESS.wtc = PROGRESS.wtc || {};
    PROGRESS.wtc[eid] = val;
    save();
  }
}
// Save typing that is still waiting for its half-second timer.
function flushEditor(eid) {
  var ta = document.getElementById("ed-" + eid);
  clearTimeout(codeTimers["l" + eid]);
  if (ta && ta.dataset.touched) editorSave(eid, ta.value);
}
// Put the current code in the editor on the page. Without this, the next redraw would take the old
// text there for new typing and save it over the code that was just put back.
function showEditorCode(eid) {
  var ta = document.getElementById("ed-" + eid),
    code = editorCode(eid);
  clearTimeout(codeTimers["l" + eid]);
  if (!ta) return;
  ta.value = code != null ? code : (GRADE[eid] && GRADE[eid].starter) || "";
  delete ta.dataset.touched;
  paintEditor(ta);
}
// Replace the learner's draft from outside the editor (a review starting or stopping).
function replaceDraft(eid, val) {
  replaceDrafts({ [eid]: val });
}
// The same for many drafts at once (an import).
function replaceDrafts(drafts) {
  codeSaveAll(drafts);
  Object.keys(drafts).forEach(showEditorCode);
}
// Old test results belong to the code that was there before, so both of these drop them.
function startPractice(eid, mode, code) {
  flushEditor(eid);
  PRACTICE[eid] = { mode: mode, code: code };
  delete RUNOUT[eid];
  showEditorCode(eid);
}
function endPractice(eid) {
  if (!PRACTICE[eid]) return;
  flushEditor(eid);
  delete PRACTICE[eid];
  delete RUNOUT[eid];
  showEditorCode(eid);
}
// Redraw the lesson after a switch, with the keyboard focus on the button that made it.
function redrawPractice(eid, button) {
  var info = exInfo(eid);
  if (!info) return;
  refreshItem(info.it.id);
  var b = document.querySelector('.ed[data-ed="' + eid + '"] ' + button);
  if (b) b.focus({ preventScroll: true });
}
// A submit from Find the bug or Write the tests. It says nothing about the learner's own answer, so the
// grader's usual bookkeeping (attempts, ticking off, reviews) is skipped for it.
function practiceSubmitted(eid, mode, passed) {
  if (mode !== "bug" || !passed) return;
  PROGRESS.dbg = PROGRESS.dbg || {};
  PROGRESS.dbg[eid] = today();
  save();
  endPractice(eid);
  toast("Bug found and fixed. That is real debugging. Your own code is back in the editor.");
}
