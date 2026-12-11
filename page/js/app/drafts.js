/* Code drafts: each exercise's code saved as the learner types (under CODEKEY in localStorage),
   and loaded back. Part of the app's shared scope: course.json sets the order. */
/* ================= code drafts ================= */
var CODEKEY = "rscc.code",
  CODE = {},
  cloudDb = null,
  cloudUserId = null;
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
  if (cloudDb && cloudUserId) {
    clearTimeout(codeTimers[eid]);
    codeTimers[eid] = setTimeout(function () {
      cloudDb
        .collection("data/users/" + cloudUserId)
        .doc("code_" + eid)
        .set({ c: val, ts: Date.now() })
        .catch(function () {});
    }, 1500);
  }
}
function codeLoadRemote(eid, ta) {
  if (!cloudDb || !cloudUserId || CODE[eid] != null) return;
  cloudDb
    .collection("data/users/" + cloudUserId)
    .doc("code_" + eid)
    .get()
    .then(function (s) {
      var d = s.exists ? s.data() : null;
      if (d && PROGRESS.codeResetAt && (d.ts || 0) < PROGRESS.codeResetAt) return; // from before a reset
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
