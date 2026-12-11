/* The "Stuck?" help shown when the TA isn't available (steps to try, and lessons that share
   words with this one), and focus mode, which shows one lesson and hides the rest. Part of the
   app's shared scope: course.json sets the order. */
/* ---------- help when the TA is not available ---------- */
var LESSON_WORDS = null;
function words(t) {
  return (t.toLowerCase().match(/[a-z_][a-z0-9_]{3,}/g) || []).filter(function (w) {
    return STOP_WORDS.indexOf(w) < 0;
  });
}
var STOP_WORDS = [
  "with",
  "that",
  "this",
  "from",
  "your",
  "then",
  "into",
  "each",
  "they",
  "them",
  "what",
  "when",
  "which",
  "will",
  "have",
  "more",
  "make",
  "print",
  "write",
  "using",
  "program",
  "function",
  "numbers",
  "value",
  "values",
  "list",
  "file",
  "code",
  "python",
  "lesson",
  "first",
  "next",
  "show",
  "their",
  "there",
  "these",
  "about",
  "only",
  "other",
  "like",
  "than",
  "some",
  "until",
  "after",
  "before",
];
function related(i) {
  if (!LESSON_WORDS) {
    LESSON_WORDS = {};
    ITEMS.forEach(function (it) {
      var ws = {};
      words(
        it.t +
          " " +
          it.learn +
          " " +
          it.ex
            .map(function (x) {
              return x.t + " " + x.p;
            })
            .join(" "),
      ).forEach(function (w) {
        ws[w] = 1;
      });
      LESSON_WORDS[it.id] = ws;
    });
  }
  var mine = LESSON_WORDS[i.id];
  return ITEMS.filter(function (o) {
    return o !== i && o.mod !== i.mod && o.kind !== "project";
  })
    .map(function (o) {
      var sc = 0,
        ow = LESSON_WORDS[o.id];
      for (var w in mine) if (ow[w]) sc++;
      return { o: o, sc: sc + (PROGRESS.done[o.id] ? 0.5 : 0) };
    })
    .filter(function (x) {
      return x.sc >= 2;
    })
    .sort(function (a, b) {
      return b.sc - a.sc;
    })
    .slice(0, 3)
    .map(function (x) {
      return x.o;
    });
}
function stuckBlock(i) {
  var rel = related(i);
  return (
    '<section class="stuck"><h4 class="lbl" style="margin:0">Stuck?</h4><ol><li>Open the next hint on the exercise. Each one gives a little more away.</li><li>Open the worked example in the Rust Playground and change one thing at a time.</li><li>Read the compiler error from the top: it names the line and usually the fix. <code>rustc --explain E0382</code> explains any error code.</li>' +
    (rel.length
      ? "<li>These lessons cover similar ground: " +
        rel
          .map(function (o) {
            return (
              '<button class="linkbtn" data-act="open" data-id="' +
              esc(o.id) +
              '">' +
              esc(o.id + " " + o.t) +
              "</button>"
            );
          })
          .join(", ") +
        ".</li>"
      : "") +
    '</ol><p class="note">The TA can answer questions in the online version of this course.</p></section>'
  );
}

/* ---------- focus mode ---------- */
function setFocus(id) {
  FOCUS = id;
  document.documentElement.classList.toggle("focusing", !!id);
  document.querySelectorAll("details.item.focused").forEach(function (d) {
    d.classList.remove("focused");
  });
  var bar = document.getElementById("focusbar");
  if (id) {
    var d = document.querySelector('details.item[data-item="' + id + '"]');
    if (d) {
      d.classList.add("focused");
      if (!d.open) {
        d.open = true;
      }
      d.scrollIntoView({ block: "start" });
    }
    if (!bar) {
      bar = document.createElement("button");
      bar.id = "focusbar";
      bar.type = "button";
      bar.dataset.act = "focus";
      bar.innerHTML = "Leave focus mode <kbd>Esc</kbd>";
      document.body.appendChild(bar);
    }
    bar.hidden = false;
  } else if (bar) bar.hidden = true;
  document.querySelectorAll(".focusbtn").forEach(function (b) {
    b.textContent = FOCUS === b.dataset.id ? "Leave focus mode" : "Focus mode";
  });
}
var _hl2 = highlight;
highlight = function (root) {
  _hl2(root);
  if (FOCUS) {
    var d = document.querySelector('details.item[data-item="' + FOCUS + '"]');
    if (d) d.classList.add("focused");
    else setFocus(null);
  }
};
window.addEventListener("hashchange", function () {
  if (FOCUS) setFocus(null);
});
document.addEventListener("keydown", function (e) {
  if (e.key === "Escape" && FOCUS && !e.defaultPrevented && !document.querySelector("#pal:not([hidden])")) {
    setFocus(null);
  }
});
