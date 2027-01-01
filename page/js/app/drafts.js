/* Code drafts: each exercise's code saved as the learner types (under CODEKEY in localStorage),
   and loaded back. Part of the app's shared scope: course.json sets the order. */
/* ================= code drafts ================= */
var CODEKEY = "rscc.code",
  CODE = {};
try {
  CODE = cleanCode(JSON.parse(localStorage.getItem(CODEKEY) || "{}"));
} catch (e) {
  CODE = {};
}
var codeTimers = {};
function codeSave(eid, val) {
  codeSaveAll({ [eid]: val });
}
// Every save writes all drafts, so many at once (an import) are put in place first and written once.
function codeSaveAll(drafts) {
  Object.assign(CODE, drafts);
  try {
    localStorage.setItem(CODEKEY, JSON.stringify(CODE));
  } catch (e) {}
  Object.keys(drafts).forEach(function (eid) {
    codeSync(eid, drafts[eid]);
  });
}
// Online, each draft is its own document in the learner's account.
function codeSync(eid, val) {
  if (CLOUD.db && CLOUD.userId) {
    clearTimeout(codeTimers[eid]);
    codeTimers[eid] = setTimeout(function () {
      CLOUD.db
        .collection("data/users/" + CLOUD.userId)
        .doc("code_" + eid)
        .set({ c: val, ts: Date.now() })
        .catch(function () {});
    }, 1500);
  }
}
function codeLoadRemote(eid, ta) {
  if (!CLOUD.db || !CLOUD.userId || CODE[eid] != null) return;
  var drafts = CLOUD.db.collection("data/users/" + CLOUD.userId);
  // A draft saved before the exercise was renumbered is still under its old number.
  var oldId = Object.keys(RENUMBERED).find(function (id) {
    return RENUMBERED[id] === eid;
  });
  drafts
    .doc("code_" + eid)
    .get()
    .then(function (s) {
      return s.exists || !oldId ? s : drafts.doc("code_" + oldId).get();
    })
    .then(function (s) {
      var d = s.exists ? s.data() : null;
      if (d && PROGRESS.codeResetAt && (d.ts || 0) < PROGRESS.codeResetAt) return; // from before a reset
      if (d && CODE[eid] == null) {
        CODE[eid] = d.c || "";
        if (ta && !ta.dataset.touched && !practiceMode(eid)) {
          ta.value = CODE[eid];
          paintEditor(ta);
        }
      }
    })
    .catch(function () {});
}
