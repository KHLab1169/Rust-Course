/* Try it: lesson examples the learner can run and change in place. Part of the app's shared
   scope: course.json sets the order. */
/* TRYIT:BEGIN */
/* RSRUN:BEGIN */
var RS_SRC = {};
function rsTryBlock(key, x) {
  RS_SRC[key] = x.code;
  var rows = Math.min(26, Math.max(5, x.code.split("\n").length + 1));
  return (
    '<details class="tryit"><summary>Try it: run this example here, then change it</summary>' +
    '<label class="sr-only" for="rtry-' +
    esc(key) +
    '">Example code to edit</label>' +
    '<textarea class="try-ed" id="rtry-' +
    esc(key) +
    '" rows="' +
    rows +
    '" spellcheck="false" autocapitalize="off" autocomplete="off">' +
    esc(x.code) +
    "</textarea>" +
    '<div class="try-row"><button type="button" class="btn small primary" data-act="rstryrun" data-key="' +
    esc(key) +
    '">Run</button>' +
    '<button type="button" class="btn small" data-act="rstryreset" data-key="' +
    esc(key) +
    '">Reset</button>' +
    '<span class="note">Compiled with ' +
    esc(RSG.version || "your Rust") +
    " on this computer. Nothing here is graded or saved.</span></div>" +
    '<pre class="try-out" role="status" aria-live="polite" hidden></pre></details>'
  );
}
document.addEventListener("click", function (e) {
  var b = e.target.closest && e.target.closest('[data-act="rstryrun"],[data-act="rstryreset"]');
  if (!b) return;
  var box = b.closest(".tryit"),
    ta = box.querySelector(".try-ed"),
    out = box.querySelector(".try-out");
  if (b.dataset.act === "rstryreset") {
    ta.value = RS_SRC[b.dataset.key] || "";
    out.hidden = true;
    out.textContent = "";
    return;
  }
  out.hidden = false;
  out.className = "try-out";
  out.textContent = "Compiling…";
  b.disabled = true;
  fetch("api/run", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ code: ta.value }),
  })
    .then(function (r) {
      return r.json();
    })
    .then(function (j) {
      b.disabled = false;
      if (j.error) {
        out.textContent = j.error;
        out.classList.add("err");
        return;
      }
      var t = j.stdout || "";
      if (j.stderr) t += (t && !/\n$/.test(t) ? "\n" : "") + j.stderr;
      if (j.code && j.code !== 0 && !/stopped after/.test(j.stderr || ""))
        t += (t ? "\n" : "") + "[the program exited with code " + j.code + "]";
      out.textContent = t || "(The program ran and printed nothing.)";
      if (j.code) out.classList.add("err");
    })
    .catch(function () {
      b.disabled = false;
      out.textContent = "Couldn't reach the course app. Is start.py still running?";
      out.classList.add("err");
    });
});
/* RSRUN:END */
var TRY_PY = false,
  TRY_SRC = {};
function tryBlock(key, x) {
  if (x.lang === "rust" && RSG.ok && x.code && /\bfn main\b/.test(x.code) && typeof rsTryBlock === "function")
    return rsTryBlock(key, x);
  if (!TRY_PY || (x.lang || "python") !== "python" || !x.code) return "";
  TRY_SRC[key] = x.code;
  var rows = Math.min(24, Math.max(4, x.code.split("\n").length + 1));
  return (
    '<details class="tryit"><summary>Try it: run this example, then change it</summary>' +
    '<label class="sr-only" for="try-' +
    esc(key) +
    '">Example code to edit</label>' +
    '<textarea class="try-ed" id="try-' +
    esc(key) +
    '" data-try="' +
    esc(key) +
    '" rows="' +
    rows +
    '" spellcheck="false" autocapitalize="off" autocomplete="off">' +
    esc(x.code) +
    "</textarea>" +
    '<div class="try-in"' +
    (/\binput\(/.test(x.code.replace(/fileinput\.input\(/g, "")) ? "" : " hidden") +
    '><label for="tryin-' +
    esc(key) +
    '">Input: one line for each answer the program asks for</label>' +
    '<textarea class="try-stdin" id="tryin-' +
    esc(key) +
    '" rows="2" spellcheck="false">' +
    esc((x.stdin || "").replace(/\n$/, "")) +
    "</textarea></div>" +
    '<div class="try-row"><button type="button" class="btn small primary" data-act="tryrun" data-key="' +
    esc(key) +
    '">Run</button>' +
    '<button type="button" class="btn small" data-act="tryreset" data-key="' +
    esc(key) +
    '">Reset</button>' +
    '<span class="note">Runs in the page (Python 3.14). Nothing here is graded or saved.</span></div>' +
    '<pre class="try-out" data-tryout="' +
    esc(key) +
    '" role="status" aria-live="polite" hidden></pre></details>'
  );
}
document.addEventListener("click", function (e) {
  var b = e.target.closest && e.target.closest('[data-act="tryrun"],[data-act="tryreset"]');
  if (!b) return;
  var key = b.dataset.key,
    box = b.closest(".tryit"),
    ta = box.querySelector(".try-ed"),
    out = box.querySelector(".try-out");
  var inBox = box.querySelector(".try-in"),
    stdinEl = box.querySelector(".try-stdin");
  if (b.dataset.act === "tryreset") {
    ta.value = TRY_SRC[key] || "";
    stdinEl.value = stdinEl.defaultValue;
    out.hidden = true;
    out.textContent = "";
    return;
  }
  var asks = /\binput\(/.test(ta.value.replace(/fileinput\.input\(/g, ""));
  if (asks && inBox.hidden) {
    inBox.hidden = false;
  }
  var stdin = stdinEl.value ? stdinEl.value.replace(/\n?$/, "\n") : "";
  out.hidden = false;
  out.className = "try-out";
  out.textContent = PY_RUNNER.w ? "Running..." : "Loading Python (first time only, about 14 MB)...";
  b.disabled = true;
  pyCall({ type: "run", code: ta.value, stdin: stdin }, 15000).then(
    function (res) {
      b.disabled = false;
      if (res.timeout) {
        out.textContent = "Stopped after 15 seconds. Check for a loop that never ends.";
        out.classList.add("err");
        return;
      }
      if (res.error) {
        out.textContent = res.error;
        out.classList.add("err");
        return;
      }
      var r = JSON.parse(res.result),
        err = r.err || "";
      if (/EOFError/.test(err))
        err +=
          "\n\nThe program asked for more answers than the Input box has. Add one line for each input() call, then press Run again.";
      var text = (r.out || "") + (err ? (r.out && !/\n$/.test(r.out) ? "\n" : "") + err : "");
      out.textContent = text || "(no output)";
      if (r.err) out.classList.add("err");
    },
    function () {
      b.disabled = false;
      out.textContent = "Python could not start in this browser. Copy the code and run it on your computer.";
      out.classList.add("err");
    },
  );
});
document.addEventListener(
  "keydown",
  function (e) {
    var ta = e.target;
    if (!ta || !ta.classList || !ta.classList.contains("try-ed")) return;
    if (e.key === "Tab" && !e.shiftKey && !e.ctrlKey && !e.metaKey && !e.altKey) {
      e.preventDefault();
      var s = ta.selectionStart;
      ta.setRangeText("    ", s, ta.selectionEnd, "end");
    } else if (e.key === "Enter" && (e.ctrlKey || e.metaKey)) {
      e.preventDefault();
      var btn = ta.closest(".tryit").querySelector('[data-act="tryrun"]');
      if (btn && !btn.disabled) btn.click();
    } else if (e.key === "Escape") {
      ta.blur();
    }
  },
  true,
);
/* TRYIT:END */
