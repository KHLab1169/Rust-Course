/* ERRHELP: plain-English explanations of error messages, fully offline.
   ERRHELP.rules = [{re, t (title), m (what it means), f: [what to try], l: lesson id, lt: lesson title}].
   1. "Error help" in the top bar opens a panel: paste a traceback or compiler error.
   2. Errors shown in Try it boxes and test results get a short "What this means" box under them. */
var ERRHELP = (function () {
  var rules = [];
  function esc(s) {
    return String(s).replace(/[&<>"]/g, function (c) {
      return { "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" }[c];
    });
  }
  function fill(s, m) {
    return String(s).replace(/\{(\d)\}/g, function (_, k) {
      return m[k] != null ? "<code>" + esc(m[k]) + "</code>" : "";
    });
  }
  function decode(text) {
    var out = [],
      seen = {};
    rules.forEach(function (r, i) {
      if (out.length >= 3 || seen[r.t]) return;
      var m = r.re.exec(text);
      if (m) {
        seen[r.t] = 1;
        out.push({ r: r, m: m, at: m.index, i: i });
      }
    });
    out.sort(function (a, b) {
      return a.at - b.at || a.i - b.i;
    });
    return out;
  }
  function card(hit, compact) {
    var r = hit.r,
      m = hit.m;
    return (
      '<div class="eh-card"><p class="eh-t">' +
      fill(r.t, m) +
      "</p><p>" +
      fill(r.m, m) +
      "</p>" +
      (r.f && r.f.length
        ? "<ul>" +
          r.f
            .map(function (f) {
              return "<li>" + fill(f, m) + "</li>";
            })
            .join("") +
          "</ul>"
        : "") +
      (r.l
        ? '<button type="button" class="eh-go" data-act="open" data-id="' +
          esc(r.l) +
          '">Lesson ' +
          esc(r.l) +
          (r.lt ? ": " + esc(r.lt) : "") +
          " &rarr;</button>"
        : "") +
      "</div>"
    );
  }
  function explainHTML(text, compact) {
    var hits = decode(text || "");
    if (!hits.length) return "";
    return hits
      .map(function (h) {
        return card(h, compact);
      })
      .join("");
  }
  /* ---------- the panel ---------- */
  var panel;
  function openPanel(prefill) {
    if (!panel) {
      panel = document.createElement("div");
      panel.className = "eh-panel";
      panel.setAttribute("role", "dialog");
      panel.setAttribute("aria-label", "Error help");
      panel.innerHTML =
        '<div class="eh-head"><b>Error help</b><button type="button" class="eh-x" aria-label="Close">&times;</button></div>' +
        '<label for="eh-in">Paste the error message, or the whole traceback:</label>' +
        '<textarea id="eh-in" rows="7" spellcheck="false" placeholder="For example: NameError: name \'totl\' is not defined"></textarea>' +
        '<div class="eh-out" aria-live="polite"></div><p class="eh-note">Works offline. It explains common errors; for anything else, read the last line of the message first: it usually names the problem.</p>';
      document.body.appendChild(panel);
      var ta = panel.querySelector("textarea"),
        out = panel.querySelector(".eh-out");
      ta.addEventListener("input", function () {
        var v = ta.value.trim();
        out.innerHTML = !v
          ? ""
          : explainHTML(v) ||
            '<p class="eh-none">No match for this one yet. Look at the last line of the message: it names the kind of error, and the line number above it shows where.</p>';
      });
      panel.querySelector(".eh-x").addEventListener("click", closePanel);
      panel.addEventListener("click", function (e) {
        if (e.target.closest(".eh-go")) closePanel();
      });
      document.addEventListener("keydown", function (e) {
        if (e.key === "Escape" && panel && !panel.hidden) closePanel();
      });
    }
    panel.hidden = false;
    var ta2 = panel.querySelector("textarea");
    if (prefill != null) {
      ta2.value = prefill;
      ta2.dispatchEvent(new Event("input"));
    }
    ta2.focus();
  }
  function closePanel() {
    if (panel) panel.hidden = true;
    var b = document.querySelector(".eh-btn");
    if (b) b.focus();
  }
  document.addEventListener("click", function (e) {
    var b = e.target.closest && e.target.closest(".eh-btn");
    if (b) {
      e.preventDefault();
      openPanel();
    }
  });
  /* ---------- automatic explanations under errors ---------- */
  var SEL = ".try-out.err, .tests > pre.tdet, .tests li.no > div";
  function textOf(el) {
    if (el.tagName === "DIV")
      return [].map
        .call(el.querySelectorAll(":scope > pre"), function (p) {
          return p.textContent;
        })
        .join("\n");
    return el.textContent || "";
  }
  function annotate() {
    document.querySelectorAll(SEL).forEach(function (el) {
      var text = textOf(el),
        key = String(text.length) + text.slice(0, 40);
      if (el.dataset.ehFor === key) return;
      el.dataset.ehFor = key;
      var old =
        el.tagName === "DIV"
          ? el.querySelector(":scope > .eh-auto")
          : el.nextElementSibling && el.nextElementSibling.classList.contains("eh-auto")
            ? el.nextElementSibling
            : null;
      if (old) old.remove();
      var html = text.trim() ? explainHTML(text, true) : "";
      if (!html) return;
      var box = document.createElement("details");
      box.className = "eh-auto";
      box.open = true;
      box.innerHTML = "<summary>What this means</summary>" + html;
      if (el.tagName === "DIV") el.appendChild(box);
      else el.insertAdjacentElement("afterend", box);
    });
  }
  var pending = 0;
  if (typeof MutationObserver !== "undefined") {
    new MutationObserver(function () {
      if (!pending)
        pending = requestAnimationFrame(function () {
          pending = 0;
          annotate();
        });
    }).observe(document.documentElement, { childList: true, subtree: true, characterData: true });
  }
  function show(i) {
    openPanel();
    var r = rules[i];
    if (!r) return;
    panel.querySelector(".eh-out").innerHTML = card({ r: r, m: [] });
  }
  return {
    add: function (list) {
      rules = rules.concat(list);
    },
    explain: explainHTML,
    open: openPanel,
    decode: decode,
    show: show,
    list: function () {
      return rules;
    },
  };
})();
