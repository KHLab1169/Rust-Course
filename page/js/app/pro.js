(function () {
  /* 'How a pro writes it' notes for Rust: idioms beyond what the tests and Clippy's default lints check.
   proNotesRs(code) -> [{line, rule, concept, title, msg, ex}]. Works on the source text (no compiler). */
  var PRO_AFTER = DERIVED.pro_after;
  var PRO_SKIP = DERIVED.pro_skip;
  var PRO_LANG = DERIVED.lang;
  /* Hook: after a fully passing check, compute the notes, keep the ones this lesson has earned, and show them
   under the style notes. Runs inside the app's scope. */
  var proPos = null;
  function proLessonPos(id) {
    if (!proPos) {
      proPos = {};
      var k = 0;
      TRACK1_MODULES.forEach(function (m) {
        m.items.forEach(function (it) {
          if (!(it.id in proPos)) proPos[it.id] = k++;
        });
      });
    }
    return id in proPos ? proPos[id] : -1;
  }
  function proKeep(eid, notes) {
    var info = exInfo(eid);
    if (!info) return [];
    var here = proLessonPos(info.it.id),
      skip = PRO_SKIP[eid] || [];
    return notes
      .filter(function (n) {
        var need = PRO_AFTER[n.rule];
        return (
          need &&
          skip.indexOf(n.rule) < 0 &&
          here >= 0 &&
          proLessonPos(need) >= 0 &&
          here >= proLessonPos(need)
        );
      })
      .slice(0, 3);
  }
  function proPassed(r) {
    return (
      r &&
      r.tests &&
      r.tests.length &&
      r.tests.every(function (t) {
        return t.ok;
      })
    );
  }
  function proCode(eid) {
    var ta = document.getElementById("ed-" + eid);
    return ta ? ta.value : editorCode(eid) || "";
  }
  function proShow(eid, notes) {
    var r = RUNOUT[eid];
    if (!r) return;
    r.pro = proKeep(eid, notes || []);
    var info = exInfo(eid);
    if (info) refreshItem(info.it.id);
  }
  function proRun(eid) {
    var r = RUNOUT[eid];
    if (!proPassed(r)) return;
    var code = proCode(eid);
    if (PRO_LANG === "rs") {
      try {
        proShow(eid, PRO_RS.notes(code));
      } catch (e) {}
      return;
    }
    pyCall(
      {
        type: "run",
        code: PRO_PY + "\nimport json as _pj\nprint(_pj.dumps(pro_notes(" + JSON.stringify(code) + ")))",
        stdin: "",
      },
      8000,
    )
      .then(function (res) {
        try {
          var o = JSON.parse(res.result);
          var line = (o.out || "").trim().split("\n").pop();
          proShow(eid, JSON.parse(line));
        } catch (e) {}
      })
      .catch(function () {});
  }
  function proWrap(name, get, set) {
    var orig = get();
    if (typeof orig !== "function") return;
    set(function (eid, mode) {
      var r = RUNOUT[eid];
      if (r) r.pro = null;
      var p = orig.apply(this, arguments);
      var after = function () {
        if (name === "rsCheck" || mode === "check") proRun(eid);
      };
      if (p && typeof p.then === "function") p.then(after, function () {});
      else after();
      return p;
    });
  }
  if (PRO_LANG === "rs" && typeof rsCheck === "function")
    proWrap(
      "rsCheck",
      function () {
        return rsCheck;
      },
      function (f) {
        rsCheck = f;
      },
    );
  else if (typeof doRun === "function")
    proWrap(
      "doRun",
      function () {
        return doRun;
      },
      function (f) {
        doRun = f;
      },
    );
  var _proStyle = styleBlock;
  styleBlock = function (r) {
    var html = _proStyle.apply(this, arguments);
    if (!r || !r.pro || !r.pro.length) return html;
    return (
      html +
      '<div class="pro"><p class="sublbl">How a pro would write it</p><ul>' +
      r.pro
        .map(function (n) {
          return (
            '<li><p><span class="ln">line ' +
            n.line +
            "</span><b>" +
            esc(n.title) +
            ".</b> " +
            esc(n.msg) +
            '</p><pre class="pro-ex"><code>' +
            esc(n.ex) +
            "</code></pre></li>"
          );
        })
        .join("") +
      '</ul><p class="note">Your answer passes. These are optional polish an experienced developer would add; they never change your grade.</p></div>'
    );
  };
})();
