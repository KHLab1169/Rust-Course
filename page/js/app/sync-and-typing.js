/* Saved state the files after this one share (quick-check answers, checklists, reviews, focus),
   keeping this tab in step when another open tab of the course saves, and saving typing before
   the page redraws. Part of the app's shared scope: course.json sets the order. */
/* ================= polish layer 2 ================= */
var CHECKS = (window.PYCC_CONTENT || {}).checks || {},
  CHECKLISTS = (window.PYCC_CONTENT || {}).chk || {};
PROGRESS.qc = PROGRESS.qc || {};
PROGRESS.qcOut = PROGRESS.qcOut || {};
PROGRESS.chk = PROGRESS.chk || {};
PROGRESS.alog = PROGRESS.alog || [];
var COMPARE = {},
  FOCUS = null,
  REVIEW = {};
// Reviews under way: {exercise id: its lesson, the learner's own answer, date}.
function cleanReview(raw) {
  var out = renumberKeys(raw || {});
  Object.keys(RENUMBERED).forEach(function (oldId) {
    var eid = RENUMBERED[oldId],
      info = out[eid] && exInfo(eid);
    if (info) out[eid].lid = info.it.id;
  });
  return out;
}
try {
  REVIEW = cleanReview(JSON.parse(localStorage.getItem("rscc.review") || "{}"));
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
    if (e.key === KEY) PROGRESS = cleanState(JSON.parse(e.newValue));
    else if (e.key === CODEKEY) CODE = cleanCode(JSON.parse(e.newValue));
    else if (e.key === "rscc.review") REVIEW = cleanReview(JSON.parse(e.newValue));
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
    if (editorCode(id) !== ta.value) {
      clearTimeout(codeTimers["l" + id]);
      editorSave(id, ta.value);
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
