/* Search (Ctrl+K): the index of lessons and exercises and the search box, and the buttons for
   search, continue, reset code and next exercise. Part of the app's shared scope: course.json sets
   the order. */
/* ---------- search ---------- */
var SEARCH_INDEX = null,
  searchSelected = 0,
  searchRows = [];
function buildIdx() {
  SEARCH_INDEX = [];
  ITEMS.forEach(function (i) {
    var dp = DEEP[i.id];
    SEARCH_INDEX.push({
      k: "Lesson",
      id: i.id,
      lid: i.id,
      t: i.t,
      sub: trackName(i.mod.track) + " · " + i.mod.n + " " + i.mod.t,
      tt: (i.id + " " + i.t).toLowerCase(),
      txt: (
        i.learn +
        " " +
        i.mod.t +
        (dp ? " " + dp.idea.join(" ") + " " + dp.keys.join(" ") : "")
      ).toLowerCase(),
    });
    i.ex.forEach(function (x) {
      SEARCH_INDEX.push({
        k: "Exercise",
        id: x.id,
        lid: i.id,
        t: x.t,
        sub: i.id + " " + i.t,
        tt: (x.id + " " + x.t).toLowerCase(),
        txt: (x.p || "").toLowerCase(),
      });
    });
  });
}
function palHtml() {
  return '<div class="pal-box" role="dialog" aria-modal="true" aria-label="Search the course"><div class="pal-in"><svg viewBox="0 0 20 20" aria-hidden="true"><circle cx="8.5" cy="8.5" r="5.5" fill="none" stroke="currentColor" stroke-width="2"/><path d="M13 13l4 4" stroke="currentColor" stroke-width="2" stroke-linecap="round"/></svg><input id="pal-q" type="text" placeholder="Search lessons and exercises: try \'borrow\', \'trait\' or 4.2" autocomplete="off" spellcheck="false" aria-controls="pal-r"><button type="button" class="pal-x" data-act="palclose">Esc</button></div><ul id="pal-r" role="listbox" aria-label="Matching lessons and exercises"></ul><p class="pal-f"><span><kbd>↑</kbd><kbd>↓</kbd> move</span><span><kbd>Enter</kbd> open</span><span><kbd>Esc</kbd> close</span></p></div>';
}
function palSearch(q) {
  if (!SEARCH_INDEX) buildIdx();
  q = q.trim().toLowerCase();
  if (!q) {
    var n = resumeItem(),
      start = n ? ITEMS.indexOf(n) : 0;
    return ITEMS.slice(start, start + 6).map(function (i, k) {
      return {
        k: k ? "Coming up" : "Continue",
        id: i.id,
        lid: i.id,
        t: i.t,
        sub: trackName(i.mod.track) + " · " + i.mod.t,
      };
    });
  }
  var words = q.split(/\s+/);
  return SEARCH_INDEX.map(function (r) {
    var sc = 0;
    for (var w = 0; w < words.length; w++) {
      var x = words[w],
        inT = r.tt.indexOf(x),
        inB = r.txt.indexOf(x);
      if (inT < 0 && inB < 0) return null;
      sc += inT === 0 ? 6 : inT > 0 ? 4 : 1;
    }
    if (r.id.toLowerCase() === q) sc += 20;
    if (r.k === "Lesson") sc += 0.5;
    return { r: r, sc: sc };
  })
    .filter(Boolean)
    .sort(function (a, b) {
      return b.sc - a.sc;
    })
    .slice(0, 40)
    .map(function (x) {
      return x.r;
    });
}
function palRender() {
  var q = document.getElementById("pal-q").value;
  searchRows = palSearch(q);
  searchSelected = Math.min(searchSelected, Math.max(0, searchRows.length - 1));
  var ul = document.getElementById("pal-r");
  ul.innerHTML = searchRows.length
    ? searchRows
        .map(function (r, k) {
          var done = r.k === "Exercise" ? !!PROGRESS.ex[r.id] : !!PROGRESS.done[r.id];
          return (
            '<li role="option" id="pal-o' +
            k +
            '" aria-selected="' +
            (k === searchSelected) +
            '" data-k="' +
            k +
            '"><span class="pk2">' +
            esc(r.k) +
            '</span><span class="pt2"><b>' +
            esc(r.id + " " + r.t) +
            "</b><small>" +
            esc(r.sub) +
            "</small></span>" +
            (done ? '<span class="pdone" title="Done">✓</span>' : "") +
            "</li>"
          );
        })
        .join("")
    : '<li class="pal-none">Nothing matches &ldquo;' + esc(q) + "&rdquo;. Try a shorter word.</li>";
  document
    .getElementById("pal-q")
    .setAttribute("aria-activedescendant", searchRows.length ? "pal-o" + searchSelected : "");
  var cur = document.getElementById("pal-o" + searchSelected);
  if (cur) cur.scrollIntoView({ block: "nearest" });
}
var palFrom = null; // what had the focus before the search opened
function palOpen() {
  palFrom = document.activeElement;
  var p = document.getElementById("pal");
  if (!p) {
    p = document.createElement("div");
    p.id = "pal";
    p.className = "pal";
    p.innerHTML = palHtml();
    document.body.appendChild(p);
    p.addEventListener("mousedown", function (e) {
      if (e.target === p) palClose();
    });
    p.querySelector("#pal-q").addEventListener("input", function () {
      searchSelected = 0;
      palRender();
    });
    p.querySelector("#pal-r").addEventListener("click", function (e) {
      var li = e.target.closest("li[data-k]");
      if (li) {
        searchSelected = +li.dataset.k;
        palGo();
      }
    });
  }
  p.hidden = false;
  document.documentElement.classList.add("pal-on");
  searchSelected = 0;
  var q = p.querySelector("#pal-q");
  q.value = "";
  palRender();
  setTimeout(function () {
    q.focus();
  }, 0);
}
function palClose() {
  var p = document.getElementById("pal");
  if (p) p.hidden = true;
  document.documentElement.classList.remove("pal-on");
  if (palFrom && palFrom.isConnected) palFrom.focus({ preventScroll: true });
  palFrom = null;
}
function palGo() {
  var r = searchRows[searchSelected];
  if (!r) return;
  palClose();
  openItem(r.lid);
  if (r.id !== r.lid)
    setTimeout(function () {
      var el =
        document.querySelector('[data-ed="' + r.id + '"]') ||
        document.querySelector('input[data-act="ex"][data-id="' + r.id + '"]');
      var li = el && el.closest("li");
      if (li) {
        li.scrollIntoView({ block: "start" });
        li.classList.add("flash");
        setTimeout(function () {
          li.classList.remove("flash");
        }, 1600);
      }
    }, 160);
}
document.addEventListener("keydown", function (e) {
  var p = document.getElementById("pal"),
    on = p && !p.hidden;
  if ((e.key === "k" || e.key === "K") && (e.ctrlKey || e.metaKey)) {
    e.preventDefault();
    on ? palClose() : palOpen();
    return;
  }
  if (!on) {
    var t = e.target,
      typing =
        t &&
        (t.tagName === "INPUT" || t.tagName === "TEXTAREA" || t.tagName === "SELECT" || t.isContentEditable);
    if (e.key === "/" && !typing && !e.ctrlKey && !e.metaKey) {
      e.preventDefault();
      palOpen();
    }
    return;
  }
  if (e.key === "Escape") {
    e.preventDefault();
    palClose();
  } else if (e.key === "ArrowDown") {
    e.preventDefault();
    searchSelected = Math.min(searchRows.length - 1, searchSelected + 1);
    palRender();
  } else if (e.key === "ArrowUp") {
    e.preventDefault();
    searchSelected = Math.max(0, searchSelected - 1);
    palRender();
  } else if (e.key === "Enter") {
    e.preventDefault();
    palGo();
  }
});

/* ---------- extra buttons ---------- */
document.addEventListener("click", function (e) {
  var b = e.target.closest("[data-act]");
  if (!b) return;
  var a = b.dataset.act,
    id = b.dataset.id;
  if (a === "search") palOpen();
  else if (a === "palclose") palClose();
  else if (a === "continue") {
    var n = resumeItem();
    if (n) openItem(n.id);
    else go("curriculum");
  } else if (a === "resetcode") {
    if (!b.dataset.armed) {
      b.dataset.armed = "1";
      b.textContent = "Click again to replace your code";
      setTimeout(function () {
        if (b.isConnected) {
          delete b.dataset.armed;
          b.textContent = "Reset to starter code";
        }
      }, 3500);
      return;
    }
    var ta = document.getElementById("ed-" + id),
      sp = GRADE[id];
    if (!ta || !sp) return;
    editText(ta, 0, ta.value.length, sp.starter || "");
    editorSave(id, ta.value);
    delete b.dataset.armed;
    b.textContent = "Reset to starter code";
    toast("Starter code restored. Press " + MOD_KEY + "+Z to undo.");
  } else if (a === "nextex") {
    var nx = nextExId(id),
      info = exInfo(id);
    var target = nx ? document.querySelector('[data-ed="' + nx + '"]') : null;
    if (target) {
      var li = target.closest("li") || target;
      li.scrollIntoView({ block: "start", behavior: "smooth" });
      var t2 = document.getElementById("ed-" + nx);
      if (t2)
        setTimeout(function () {
          t2.focus({ preventScroll: true });
        }, 350);
    } else if (info) {
      var row = document.querySelector('[data-body="' + info.it.id + '"] .endrow');
      if (row) row.scrollIntoView({ block: "center", behavior: "smooth" });
    }
  }
});
