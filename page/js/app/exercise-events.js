/* Click and change handlers for the buttons the files above add to lessons and exercises
   (text size, go to line, copy code, compare, quick checks, checklists, reviews, focus mode,
   downloads).
   Part of the app's shared scope: course.json sets the order. */
/* ---------- events ---------- */
document.addEventListener("click", function (e) {
  var b = e.target.closest("[data-act]");
  if (!b || b.tagName === "INPUT") return;
  var a = b.dataset.act,
    id = b.dataset.id;
  if (a === "edfs") {
    editorFontStep = Math.max(0, Math.min(EDITOR_FONT_SIZES.length - 1, editorFontStep + +b.dataset.v));
    try {
      localStorage.setItem("rscc.edfs", String(editorFontStep));
    } catch (_) {}
    applyEditorFontSize();
  } else if (a === "gotoline") gotoLine(id, +b.dataset.line);
  else if (a === "copycode") {
    var ta = document.getElementById("ed-" + id),
      v = ta ? ta.value : "";
    if (navigator.clipboard && navigator.clipboard.writeText) {
      navigator.clipboard.writeText(v).then(
        function () {
          toast("Code copied");
        },
        function () {
          ta.focus();
          ta.select();
          toast("Press " + MOD_KEY + "+C to copy");
        },
      );
    } else {
      ta.focus();
      ta.select();
      toast("Press " + MOD_KEY + "+C to copy");
    }
  } else if (a === "compare") {
    if (COMPARE[id]) delete COMPARE[id];
    else COMPARE[id] = 1;
    var inf = exInfo(id);
    if (inf) refreshItem(inf.it.id);
  } else if (a === "qc") {
    var p = id.split("|"),
      lid = p[0];
    if (PROGRESS.qc[id] == null) {
      PROGRESS.qc[id] = +b.dataset.n;
      save();
      refreshItem(lid);
    }
  } else if (a === "showout") {
    PROGRESS.qcOut[id] = 1;
    save();
    refreshItem(id);
  } else if (a === "dxout") {
    PROGRESS.qcOut[id] = 1;
    save();
    refreshItem(id.split("|")[0]);
  } else if (a === "chkdone") {
    if (!PROGRESS.ex[id]) {
      PROGRESS.ex[id] = today();
      countActivity(1);
      save();
    }
    var inf2 = exInfo(id);
    if (inf2) refreshItem(inf2.it.id);
    toast("Exercise ticked off.");
  } else if (a === "revstart") startReview(id);
  else if (a === "revcancel") stopReview(id, true);
  else if (a === "focus") {
    setFocus(FOCUS === id || !id ? null : id);
  } else if (a === "zipcode") downloadAnswers();
});
document.addEventListener("change", function (e) {
  var el = e.target;
  if (!el || !el.dataset) return;
  if (el.dataset.chki) {
    var p = el.dataset.chki.split("|"),
      eid = p[0],
      k = +p[1],
      got = (PROGRESS.chk[eid] = PROGRESS.chk[eid] || []);
    var at = got.indexOf(k);
    if (el.checked && at < 0) got.push(k);
    else if (!el.checked && at >= 0) got.splice(at, 1);
    save();
    var inf = exInfo(eid);
    if (inf) refreshItem(inf.it.id);
  } else if (el.dataset.act === "cmpstrip") {
    CMP_STRIP = el.checked;
    var cm = el.closest(".ed");
    var t = cm && cm.querySelector("textarea.code-ed");
    if (t) {
      var inf3 = exInfo(t.dataset.code);
      if (inf3) refreshItem(inf3.it.id);
    }
  }
});
