/* Checks inside a lesson: quick-check questions, checklists, and reviews, where the learner
   writes a finished exercise again from memory and the tests mark it. Part of the app's shared
   scope: course.json sets the order. */
/* ---------- quick checks ---------- */
function outHidden(lid) {
  var qs = CHECKS[lid];
  if (!qs || PROGRESS.qcOut[lid]) return false;
  return qs.some(function (q, k) {
    return q.kind === "predict" && PROGRESS.qc[lid + "|" + k] == null;
  });
}
function quickChecks(i) {
  var qs = CHECKS[i.id];
  if (!qs || !qs.length) return "";
  return (
    '<section class="qc"><h4 class="lbl">Quick check' +
    (qs.length > 1 ? "s" : "") +
    "</h4>" +
    qs
      .map(function (q, k) {
        var key = i.id + "|" + k,
          ch = PROGRESS.qc[key],
          done = ch != null;
        var opts = q.options
          .map(function (o, n) {
            var cls = done ? (n === q.answer ? " right" : n === ch ? " wrong" : "") : "";
            return (
              '<button type="button" class="qcopt' +
              cls +
              '" data-act="qc" data-id="' +
              esc(key) +
              '" data-n="' +
              n +
              '"' +
              (done ? " disabled" : "") +
              "><code>" +
              esc(o) +
              "</code></button>"
            );
          })
          .join("");
        return (
          '<div class="qcq"><p>' +
          esc(q.q) +
          '</p><div class="code"><pre><code class="language-rust">' +
          esc(q.code) +
          '</code></pre></div><div class="qcopts">' +
          opts +
          "</div>" +
          (done
            ? '<p class="qcx ' +
              (ch === q.answer ? "ok" : "no") +
              '"><b>' +
              (ch === q.answer ? "Right." : "Not quite.") +
              "</b> " +
              esc(q.explain) +
              "</p>"
            : "") +
          "</div>"
        );
      })
      .join("") +
    "</section>"
  );
}

/* ---------- checklists ---------- */
function checklistBlock(i, e) {
  var items = CHECKLISTS[e.id],
    spec = GRADE[e.id];
  if (!items || (spec && !spec.partial)) return "";
  var got = PROGRESS.chk[e.id] || [],
    n = items.filter(function (_, k) {
      return got.indexOf(k) >= 0;
    }).length;
  return (
    '<div class="chkl"><p class="sublbl">Checklist &middot; ' +
    n +
    " of " +
    items.length +
    "</p><ul>" +
    items
      .map(function (t, k) {
        var on = got.indexOf(k) >= 0;
        return (
          '<li><label class="chk"><input type="checkbox" data-chki="' +
          e.id +
          "|" +
          k +
          '"' +
          (on ? " checked" : "") +
          "><span" +
          (on ? ' class="done"' : "") +
          ">" +
          esc(t) +
          "</span></label></li>"
        );
      })
      .join("") +
    "</ul>" +
    (n === items.length && !PROGRESS.ex[e.id]
      ? '<div class="row"><button class="btn small primary" data-act="chkdone" data-id="' +
        e.id +
        '">Everything is done: tick off the exercise</button></div>'
      : "") +
    "</div>"
  );
}

/* ---------- reviews with tests ---------- */
function reviewEx(it) {
  return it.ex.find(function (x) {
    var g = GRADE[x.id];
    return g && !g.partial;
  });
}
function revStartBtn(it) {
  var x = reviewEx(it);
  return x
    ? '<button class="btn small primary" data-act="revstart" data-id="' +
        x.id +
        '" title="Solve ' +
        esc(x.t) +
        ' again from a blank editor. Passing the tests completes the review.">Review with tests</button>'
    : "";
}
function reviewBanner(e) {
  return (
    '<div class="revmode"><div><b>Review mode</b><span>Solve it again from the starter code, without hints or the solution. Passing all the tests completes the review.</span></div><div class="row"><button class="btn small" data-act="revcancel" data-id="' +
    e.id +
    '">Stop and restore my earlier answer</button></div></div>'
  );
}
function startReview(eid) {
  var info = exInfo(eid);
  if (!info) return;
  endPractice(eid);
  // A review that is already under way goes on: starting over would replace the learner's own answer
  // in the backup with the review's code.
  if (!REVIEW[eid]) {
    flushEditor(eid);
    REVIEW[eid] = { lid: info.it.id, backup: CODE[eid] != null ? CODE[eid] : null, at: today() };
    saveReview();
    replaceDraft(eid, (GRADE[eid] && GRADE[eid].starter) || "");
    delete RUNOUT[eid];
  }
  shownSol.delete(eid);
  openItem(info.it.id);
  setTimeout(function () {
    var el = document.querySelector('[data-ed="' + eid + '"]');
    if (el) {
      el.closest("li").scrollIntoView({ block: "start" });
      var t = document.getElementById("ed-" + eid);
      if (t) t.focus({ preventScroll: true });
    }
  }, 200);
}
function stopReview(eid, restore) {
  var rv = REVIEW[eid];
  if (!rv) return;
  endPractice(eid);
  if (restore && rv.backup != null) replaceDraft(eid, rv.backup);
  delete REVIEW[eid];
  saveReview();
  delete RUNOUT[eid];
  refreshItem(rv.lid);
}
function finishReview(eid) {
  var rv = REVIEW[eid];
  if (!rv) return;
  delete REVIEW[eid];
  saveReview();
  if (PROGRESS.rev[rv.lid]) reviewItem(rv.lid);
  else {
    toast("Review passed.");
    refreshItem(rv.lid);
  }
}
