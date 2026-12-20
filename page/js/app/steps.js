/* Step through: an ownership timeline for a lesson example, one line at a time.
   The steps come from the lesson's steps.json (see lessons/README.md). Each step names the line that
   has just run, a note, and every variable in scope with its state: owner, copy, moved, ref, mut-ref,
   ended (a borrow past its last use) or dropped. Nothing is saved: closing the panel or leaving the lesson starts it over. */
var STEP_AT = {};
var STEP_NAMES = {
  owner: "owns",
  copy: "copy",
  moved: "moved out",
  ref: "borrows",
  "mut-ref": "borrows mutably",
  ended: "borrow ended",
  dropped: "dropped",
};

function stepsExample(key) {
  var p = key.split("|");
  if (p[0] === "eg") {
    var c = lessonContent(p[1]);
    return c && c.example;
  }
  if (p[0] === "dx") {
    var d = DEEP[p[1]];
    return d && d.examples && d.examples[+p[2]];
  }
  return null;
}

function stepsBlock(key, x) {
  if (!x || !x.steps) return "";
  return '<div class="steps" id="st-' + esc(key) + '">' + stepsInner(key, x) + "</div>";
}

function stepVarRow(name, v, vars) {
  var lent = Object.keys(vars).filter(function (n) {
    return vars[n].to === name && vars[n].state !== "dropped";
  });
  var what = STEP_NAMES[v.state] + (v.to ? " <code>" + esc(v.to) + "</code>" : "");
  if (lent.length && v.state === "owner") {
    what +=
      ", lent to " +
      lent
        .map(function (n) {
          return "<code>" + esc(n) + "</code>";
        })
        .join(" and ");
  }
  return (
    '<tr class="st-' +
    v.state +
    '"><th scope="row"><code>' +
    esc(name) +
    '</code></th><td><span class="st-badge">' +
    what +
    "</span></td><td>" +
    (v.value ? "<code>" + esc(v.value) + "</code>" : "") +
    "</td></tr>"
  );
}

function stepsInner(key, x) {
  var at = STEP_AT[key];
  if (at == null) {
    return (
      '<button type="button" class="btn small" data-act="steps" data-id="' +
      esc(key) +
      '" data-n="0">Step through ownership</button>'
    );
  }
  var step = x.steps[at],
    n = x.steps.length;
  var code = x.code
    .split("\n")
    .map(function (line, k) {
      var on = k + 1 === step.line;
      return (
        "<li" +
        (on ? ' class="on" aria-current="step"' : "") +
        "><code>" +
        (esc(line) || " ") +
        "</code></li>"
      );
    })
    .join("");
  var names = Object.keys(step.vars);
  var table = names.length
    ? '<table class="st-vars"><caption class="sr-only">Variables after this line</caption><thead><tr><th scope="col">Variable</th><th scope="col">State</th><th scope="col">Value</th></tr></thead><tbody>' +
      names
        .map(function (name) {
          return stepVarRow(name, step.vars[name], step.vars);
        })
        .join("") +
      "</tbody></table>"
    : '<p class="note">No variables are in scope.</p>';
  function nav(label, to, act, disabled) {
    return (
      '<button type="button" class="btn small" data-act="' +
      act +
      '" data-id="' +
      esc(key) +
      '" data-n="' +
      to +
      '"' +
      (disabled ? " disabled" : "") +
      ">" +
      label +
      "</button>"
    );
  }
  return (
    '<div class="st-panel" role="group" aria-label="Step through ownership">' +
    '<div class="st-head"><b>Step ' +
    (at + 1) +
    " of " +
    n +
    "</b> &middot; line " +
    step.line +
    "</div>" +
    '<ol class="st-code">' +
    code +
    "</ol>" +
    '<p class="st-note" aria-live="polite">' +
    inlineMarkdown(step.note) +
    "</p>" +
    table +
    '<div class="row st-nav">' +
    nav("&larr; Back", at - 1, "steps", at === 0) +
    nav("Next &rarr;", at + 1, "steps", at === n - 1) +
    nav("Start over", 0, "steps", at === 0) +
    nav("Close", -1, "steps", false) +
    '</div><p class="note st-keys">Tip: the left and right arrow keys step back and forward while you\'re in this panel.</p></div>'
  );
}

function stepsGo(key, to) {
  var x = stepsExample(key),
    box = document.getElementById("st-" + key);
  if (!x || !x.steps || !box) return;
  to = +to;
  if (to < 0) delete STEP_AT[key];
  else STEP_AT[key] = Math.min(to, x.steps.length - 1);
  var focused = document.activeElement && document.activeElement.textContent;
  box.innerHTML = stepsInner(key, x);
  var again = [].filter.call(box.querySelectorAll("button"), function (b) {
    return b.textContent === focused && !b.disabled;
  })[0];
  (again || box.querySelector("button:not([disabled])")).focus();
}

document.addEventListener("keydown", function (e) {
  if (e.key !== "ArrowLeft" && e.key !== "ArrowRight") return;
  var box = e.target.closest && e.target.closest(".steps");
  if (!box || e.altKey || e.ctrlKey || e.metaKey) return;
  var key = box.id.slice(3);
  if (STEP_AT[key] == null) return;
  e.preventDefault();
  var x = stepsExample(key);
  var to = STEP_AT[key] + (e.key === "ArrowRight" ? 1 : -1);
  if (x && to >= 0 && to < x.steps.length) stepsGo(key, to);
});
