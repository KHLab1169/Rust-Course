/* Hook: after a fully passing check, compute the notes, keep the ones this lesson has earned, and show them
   under the style notes. Runs inside the app's scope. */
var proPos = null;
function proLessonPos(id) {
  if (!proPos) { proPos = {}; var k = 0; M.forEach(function (m) { m.items.forEach(function (it) { if (!(it.id in proPos)) proPos[it.id] = k++; }); }); }
  return id in proPos ? proPos[id] : -1;
}
function proKeep(eid, notes) {
  var info = exInfo(eid); if (!info) return [];
  var here = proLessonPos(info.it.id), skip = PRO_SKIP[eid] || [];
  return notes.filter(function (n) {
    var need = PRO_AFTER[n.rule];
    return need && skip.indexOf(n.rule) < 0 && here >= 0 && proLessonPos(need) >= 0 && here >= proLessonPos(need);
  }).slice(0, 3);
}
function proPassed(r) { return r && r.tests && r.tests.length && r.tests.every(function (t) { return t.ok; }); }
function proCode(eid) { var ta = document.getElementById("ed-" + eid); return ta ? ta.value : (CODE[eid] || ""); }
function proShow(eid, notes) {
  var r = RUNOUT[eid]; if (!r) return;
  r.pro = proKeep(eid, notes || []);
  var info = exInfo(eid); if (info) refreshItem(info.it.id);
}
function proRun(eid) {
  var r = RUNOUT[eid]; if (!proPassed(r)) return;
  var code = proCode(eid);
  if (PRO_LANG === "rs") { try { proShow(eid, PRO_RS.notes(code)); } catch (e) {} return; }
  pyCall({ type: "run", code: PRO_PY + "\nimport json as _pj\nprint(_pj.dumps(pro_notes(" + JSON.stringify(code) + ")))", stdin: "" }, 8000).then(function (res) {
    try { var o = JSON.parse(res.result); var line = (o.out || "").trim().split("\n").pop(); proShow(eid, JSON.parse(line)); } catch (e) {}
  }).catch(function () {});
}
function proWrap(name, get, set) {
  var orig = get(); if (typeof orig !== "function") return;
  set(function (eid, mode) {
    var r = RUNOUT[eid]; if (r) r.pro = null;
    var p = orig.apply(this, arguments);
    var after = function () { if (name === "rsCheck" || mode === "check") proRun(eid); };
    if (p && typeof p.then === "function") p.then(after, function () {}); else after();
    return p;
  });
}
if (PRO_LANG === "rs" && typeof rsCheck === "function") proWrap("rsCheck", function () { return rsCheck; }, function (f) { rsCheck = f; });
else if (typeof doRun === "function") proWrap("doRun", function () { return doRun; }, function (f) { doRun = f; });
var _proStyle = styleBlock;
styleBlock = function (r) {
  var html = _proStyle.apply(this, arguments);
  if (!r || !r.pro || !r.pro.length) return html;
  return html + "<div class=\"pro\"><p class=\"sublbl\">How a pro would write it</p><ul>" + r.pro.map(function (n) {
    return "<li><p><span class=\"ln\">line " + n.line + "</span><b>" + esc(n.title) + ".</b> " + esc(n.msg) + "</p><pre class=\"pro-ex\"><code>" + esc(n.ex) + "</code></pre></li>";
  }).join("") + "</ul><p class=\"note\">Your answer passes. These are optional polish an experienced developer would add; they never change your grade.</p></div>";
};
(function () {
  var st = document.createElement("style");
  st.textContent = ".pro{margin-top:14px;padding:12px 14px;border:1px solid var(--line);border-radius:10px;background:var(--surface)}" +
    ".pro ul{list-style:none;margin:6px 0 0;padding:0;display:block}.pro ul li{display:block;margin:0 0 12px}.pro li p{margin:0 0 6px;line-height:1.6}" +
    ".pro .ln{display:inline-block;min-width:4.5em;color:var(--muted);font-size:.85em}" +
    ".pro .pro-ex{display:block;width:auto;height:auto;min-height:0;margin:0;padding:8px 10px;border-radius:8px;background:var(--code-bg);overflow-x:auto;font-size:.9em}";
  document.head.appendChild(st);
})();
