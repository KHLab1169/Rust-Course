/* Expanded lessons: the idea, figures, worked examples with a self-check, and key points
   that the lesson view shows around the main text (from content's "deep" part). Part of the
   app's shared scope: course.json sets the order. */
/* ================= expanded lessons ================= */
var DEEP = (window.PYCC_CONTENT || {}).deep || {};
function inlineMarkdown(t) {
  var codes = [];
  var s = esc(
    String(t).replace(/`([^`]+)`/g, function (_, c) {
      codes.push(c);
      return "\u0000" + (codes.length - 1) + "\u0000";
    }),
  );
  s = s.replace(/\*\*(.+?)\*\*/g, "<b>$1</b>");
  // eslint-disable-next-line no-control-regex -- NUL marks the code spans set aside above
  return s.replace(/\u0000(\d+)\u0000/g, function (_, n) {
    return "<code>" + esc(codes[+n]) + "</code>";
  });
}
function deepIntro(i) {
  var d = DEEP[i.id];
  if (!d) return "";
  return (
    '<section class="deep"><h4 class="lbl">The idea</h4>' +
    d.idea
      .map(function (p) {
        return "<p>" + inlineMarkdown(p) + "</p>";
      })
      .join("") +
    (d.figures || [])
      .map(function (f) {
        return (
          '<figure class="fg" role="group" aria-label="' + esc(f.alt || "") + '">' + f.html + "</figure>"
        );
      })
      .join("") +
    (typeof ANIM !== "undefined" ? ANIM.html(i.id) : "") +
    (d.how && d.how.length
      ? '<h4 class="lbl">How it works</h4><ul class="how">' +
        d.how
          .map(function (h) {
            return "<li>" + inlineMarkdown(h) + "</li>";
          })
          .join("") +
        "</ul>"
      : "") +
    "</section>"
  );
}
function deepExamples(i) {
  var d = DEEP[i.id];
  if (!d || !d.examples) return "";
  return d.examples
    .map(function (x, k) {
      var key = i.id + "|x" + k,
        c = x.check,
        hid = !!(c && c.kind !== "concept" && PROGRESS.qc[key] == null && !PROGRESS.qcOut[key]),
        lbl = x.label || (x.sample ? "Sample output" : "Output");
      var out = x.output
        ? hid
          ? '<div class="out hidout"><h4 style="margin-bottom:4px">' +
            lbl +
            '</h4><p class="note">Hidden until you answer the quick check below. <button type="button" class="linkbtn" data-act="dxout" data-id="' +
            esc(key) +
            '">Show it now</button></p></div>'
          : '<div class="out"><h4 style="margin-bottom:4px">' +
            lbl +
            "</h4><pre>" +
            esc(x.output) +
            "</pre></div>"
        : "";
      var note = x.note && !hid ? '<p class="note">' + inlineMarkdown(x.note) + "</p>" : "";
      return (
        '<section class="eg"><h4>Worked example ' +
        (k + 2) +
        "</h4>" +
        (x.title ? '<p class="egt">' + esc(x.title) + "</p>" : "") +
        codeBlock(x.code, x.lang, "dx|" + i.id + "|" + k, x.lang) +
        (x.lang === "rust"
          ? '<div class="row"><a class="btn small" href="' +
            esc(playUrl(x.code)) +
            '" target="_blank" rel="noopener">Open in Rust Playground</a></div>'
          : "") +
        stepsBlock("dx|" + i.id + "|" + k, x) +
        (hid ? tryLocked("dx|" + i.id + "|" + k, x) : tryBlock("dx|" + i.id + "|" + k, x)) +
        out +
        (c && c.kind !== "concept" ? dxCheck(key, c) + note : note + (c ? dxCheck(key, c) : "")) +
        "</section>"
      );
    })
    .join("");
}
function dxCheck(key, c) {
  var ch = PROGRESS.qc[key],
    done = ch != null;
  var opts = c.options
    .map(function (o, n) {
      var cls = done ? (n === c.answer ? " right" : n === ch ? " wrong" : "") : "";
      return (
        '<button type="button" class="qcopt dxopt' +
        cls +
        '" data-act="qc" data-id="' +
        esc(key) +
        '" data-n="' +
        n +
        '"' +
        (done ? " disabled" : "") +
        ">" +
        inlineMarkdown(o) +
        "</button>"
      );
    })
    .join("");
  return (
    '<div class="qc dxqc"><h4 class="lbl">Quick check</h4><div class="qcq"><p>' +
    inlineMarkdown(c.q) +
    '</p><div class="qcopts">' +
    opts +
    "</div>" +
    (done
      ? '<p class="qcx ' +
        (ch === c.answer ? "ok" : "no") +
        '"><b>' +
        (ch === c.answer ? "Right." : "Not quite.") +
        "</b> " +
        inlineMarkdown(c.explain) +
        "</p>"
      : "") +
    "</div></div>"
  );
}
function deepOutro(i) {
  var d = DEEP[i.id];
  if (!d) return "";
  return (
    (d.mistakes && d.mistakes.length
      ? '<section class="deep traps"><h4 class="lbl">Common mistakes</h4><ul>' +
        d.mistakes
          .map(function (m) {
            return "<li>" + inlineMarkdown(m) + "</li>";
          })
          .join("") +
        "</ul></section>"
      : "") +
    (d.keys && d.keys.length
      ? '<section class="keys"><h4 class="lbl">Key points</h4><ul>' +
        d.keys
          .map(function (k) {
            return "<li>" + inlineMarkdown(k) + "</li>";
          })
          .join("") +
        "</ul></section>"
      : "")
  );
}
