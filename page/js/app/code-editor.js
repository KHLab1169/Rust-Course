/* The code editor: colours, line numbers, indentation and keyboard editing, plus the shortcut
   key's name for this computer and the "next exercise" and "next lesson" buttons. Part of the
   app's shared scope: course.json sets the order. */
/* ================= polish layer: editor, search, navigation ================= */
var NICE_LANG = {
  rust: "Rust",
  python: "Python",
  pycon: "Python shell",
  bash: "Terminal",
  shell: "Terminal",
  text: "Text",
  markdown: "Markdown",
  md: "Markdown",
  yaml: "YAML",
  toml: "TOML",
  ini: "Settings file",
  sql: "SQL",
  xml: "XML",
  html: "HTML",
  dockerfile: "Dockerfile",
  json: "JSON",
};
var IS_MAC = /Mac|iPhone|iPad/.test(navigator.platform || navigator.userAgent || "");
var MOD_KEY = IS_MAC ? "⌘" : "Ctrl";
document.querySelectorAll(".kmod").forEach(function (k) {
  k.textContent = MOD_KEY + " K";
});

function nextExId(eid) {
  var info = exInfo(eid);
  if (!info) return null;
  var k = info.it.ex.findIndex(function (x) {
    return x.id === eid;
  });
  var n = info.it.ex[k + 1];
  return n ? n.id : null;
}
function nextLessonBtn(i) {
  var k = ITEMS.indexOf(i),
    n = ITEMS[k + 1];
  if (!n || n.mod.track !== i.mod.track) return "";
  return (
    '<button class="btn nextl" data-act="open" data-id="' +
    esc(n.id) +
    '"><span>Next lesson</span><b>' +
    esc(n.id + " " + n.t) +
    "</b></button>"
  );
}

/* ---------- code editor: colours, line numbers, indentation ---------- */
function hlPython(code) {
  if (window.hljs) {
    try {
      return window.hljs.highlight(code, { language: "rust", ignoreIllegals: true }).value;
    } catch (e) {}
  }
  return esc(code);
}
function paintEditor(ta) {
  var w = ta && ta.closest(".cm");
  if (!w) return;
  var v = ta.value;
  // The editor colours its own code. data-hl (set where this element is made) keeps highlight() off it:
  // that would guess the language on every redraw, slowly and often wrongly.
  w.querySelector(".cm-hl code").innerHTML = hlPython(v) + "\n ";
  var n = v.split("\n").length,
    g = w.querySelector(".cm-gut");
  if (g.childElementCount !== n) {
    var h = "";
    for (var k = 1; k <= n; k++) h += "<span>" + k + "</span>";
    g.innerHTML = h;
  }
}
var editorCharWidth = 0;
function charWidth(ta) {
  if (editorCharWidth) return editorCharWidth;
  var sp = document.createElement("span");
  sp.textContent = "0000000000";
  sp.style.cssText = "position:absolute;visibility:hidden;white-space:pre;font:" + getComputedStyle(ta).font;
  document.body.appendChild(sp);
  editorCharWidth = sp.getBoundingClientRect().width / 10 || 8;
  sp.remove();
  return editorCharWidth;
}
function followCaret(ta) {
  var sc = ta.closest(".cm-scroll");
  if (!sc) return;
  var v = ta.value,
    p = ta.selectionEnd,
    col = p - (v.lastIndexOf("\n", p - 1) + 1),
    row = v.slice(0, p).split("\n").length - 1;
  var lh = parseFloat(getComputedStyle(ta).lineHeight) || 20,
    y = 10 + row * lh;
  if (y < sc.scrollTop) sc.scrollTop = Math.max(0, y - 10);
  else if (y + lh > sc.scrollTop + sc.clientHeight) sc.scrollTop = y + lh - sc.clientHeight + 12;
  if (sc.scrollWidth <= sc.clientWidth) return;
  var gw = (sc.querySelector(".cm-gut") || {}).offsetWidth || 0;
  var x = gw + 12 + col * charWidth(ta);
  if (x < sc.scrollLeft + gw + 12) sc.scrollLeft = Math.max(0, x - gw - 40);
  else if (x > sc.scrollLeft + sc.clientWidth - 24) sc.scrollLeft = x - sc.clientWidth + 48;
}
function enhanceEditors(root) {
  (root || document).querySelectorAll("textarea.code-ed:not([data-cm])").forEach(function (ta) {
    ta.setAttribute("data-cm", "1");
    var lang = ta.dataset.lang || "python";
    if (lang !== "rust") return;
    var w = document.createElement("div");
    w.className = "cm";
    w.innerHTML =
      '<div class="cm-scroll"><div class="cm-row"><div class="cm-gut" aria-hidden="true"></div><div class="cm-inner"><pre class="cm-hl" aria-hidden="true"><code data-hl="1"></code></pre></div></div></div>';
    ta.parentNode.insertBefore(w, ta);
    w.querySelector(".cm-inner").appendChild(ta);
    ta.setAttribute("wrap", "off");
    ta.setAttribute("aria-label", "Code editor");
    paintEditor(ta);
    var eid = ta.dataset.code,
      spec = GRADE[eid],
      box = ta.closest(".ed");
    var tips = document.createElement("p");
    tips.className = "kbd-tips";
    tips.innerHTML =
      '<span class="fs">Text size <button type="button" data-act="edfs" data-v="-1" title="Smaller code text"><span aria-hidden="true">A\u2212</span><span class="sr-only">Smaller code text</span></button><button type="button" data-act="edfs" data-v="1" title="Larger code text"><span aria-hidden="true">A+</span><span class="sr-only">Larger code text</span></button></span><span><kbd>' +
      MOD_KEY +
      "</kbd>+<kbd>Enter</kbd> " +
      (box && box.querySelector('[data-act="run"]') ? "run" : "open in Playground") +
      "</span>" +
      (spec ? "<span><kbd>" + MOD_KEY + "</kbd>+<kbd>Shift</kbd>+<kbd>Enter</kbd> run tests</span>" : "") +
      "<span><kbd>" +
      MOD_KEY +
      "</kbd>+<kbd>/</kbd> comment lines</span><span><kbd>Tab</kbd> / <kbd>Shift</kbd>+<kbd>Tab</kbd> indent</span>";
    w.insertAdjacentElement("afterend", tips);
    var head = box && box.querySelector(".ed-h");
    if (head) {
      var tools = document.createElement("span");
      tools.className = "edtools";
      tools.innerHTML =
        '<button type="button" class="linkbtn" data-act="copycode" data-id="' +
        eid +
        '">Copy</button>' +
        (spec && testsDownloadable(spec)
          ? '<button type="button" class="linkbtn" data-act="dltests" data-id="' +
            eid +
            '" title="Download this exercise with its tests to run on your computer">Download tests</button>'
          : "") +
        (canCompare(eid)
          ? '<button type="button" class="linkbtn" data-act="compare" data-id="' +
            eid +
            '" aria-expanded="' +
            !!COMPARE[eid] +
            '">' +
            (COMPARE[eid] ? "Hide comparison" : "Compare with model answer") +
            "</button>"
          : "");
      head.appendChild(tools);
    }
    markError(ta);
    if (COMPARE[eid] && canCompare(eid)) tips.insertAdjacentHTML("afterend", compareHtml(eid, ta.value));
    if (head && spec && spec.starter && !head.querySelector("[data-act=resetcode]")) {
      var rb = document.createElement("button");
      rb.type = "button";
      rb.className = "linkbtn resetcode";
      rb.dataset.act = "resetcode";
      rb.dataset.id = eid;
      rb.textContent = "Reset to starter code";
      tools.appendChild(rb);
    }
  });
}
var LASTRUN = {};
var _doRun = doRun;
var LASTMODE = {};
doRun = function (eid, mode) {
  var ta = document.getElementById("ed-" + eid);
  LASTRUN[eid] = ta ? ta.value : editorCode(eid) || "";
  LASTMODE[eid] = mode;
  return _doRun(eid, mode);
};
var _highlight = highlight;
highlight = function (root) {
  _highlight(root);
  enhanceEditors(root || document);
};

function editText(ta, a, b, text) {
  ta.focus();
  ta.setSelectionRange(a, b);
  var ok;
  try {
    ok = text
      ? document.execCommand("insertText", false, text)
      : a === b
        ? true
        : document.execCommand("delete");
  } catch (e) {
    ok = false;
  }
  if (!ok) {
    ta.setRangeText(text, a, b, "end");
    ta.dispatchEvent(new Event("input", { bubbles: true }));
  }
}
document.addEventListener(
  "keydown",
  function (e) {
    var ta = e.target;
    if (!ta || !ta.closest || !ta.closest(".cm") || ta.tagName !== "TEXTAREA") return;
    var v = ta.value,
      s = ta.selectionStart,
      en = ta.selectionEnd;
    function ls(p) {
      return v.lastIndexOf("\n", p - 1) + 1;
    }
    function stop() {
      e.preventDefault();
      e.stopImmediatePropagation();
    }
    if (e.key === "Tab" && !e.ctrlKey && !e.metaKey && !e.altKey) {
      var a = ls(s),
        multi = v.slice(s, en).indexOf("\n") >= 0;
      if (!multi && !e.shiftKey) {
        stop();
        var col = s - a;
        editText(ta, s, en, "    ".slice(col % 4));
        return;
      }
      stop();
      var b = en;
      if (b > s && v[b - 1] === "\n") b--;
      var le = v.indexOf("\n", b);
      if (le < 0) le = v.length;
      var lines = v.slice(a, le).split("\n");
      var out = lines
        .map(function (l) {
          return e.shiftKey ? l.replace(/^ {1,4}/, "") : l.length ? "    " + l : l;
        })
        .join("\n");
      if (out === v.slice(a, le)) return;
      var firstShift = e.shiftKey
        ? -(lines[0].length - lines[0].replace(/^ {1,4}/, "").length)
        : lines[0].length
          ? 4
          : 0;
      editText(ta, a, le, out);
      if (multi) ta.setSelectionRange(a, a + out.length);
      else {
        var c = Math.max(a, s + firstShift);
        ta.setSelectionRange(c, c);
      }
    } else if (e.key === "Enter" && !e.ctrlKey && !e.metaKey && !e.shiftKey && !e.altKey && !e.isComposing) {
      var a2 = ls(s),
        line = v.slice(a2, s),
        ind = (line.match(/^ */) || [""])[0];
      if (/[{([]\s*(\/\/.*)?$/.test(line) && !/^\s*\/\//.test(line)) ind += "    ";
      stop();
      editText(ta, s, en, "\n" + ind);
    } else if (e.key === "}" && s === en && /^ {4,}$/.test(v.slice(ls(s), s))) {
      stop();
      editText(ta, s - 4, s, "}");
    } else if (e.key === "Backspace" && s === en && s > 0) {
      var a3 = ls(s),
        before = v.slice(a3, s);
      if (before.length && /^ +$/.test(before)) {
        var k = before.length % 4 || 4;
        stop();
        editText(ta, s - k, s, "");
      }
    } else if (e.key === "/" && (e.ctrlKey || e.metaKey)) {
      stop();
      var a4 = ls(s),
        b4 = en;
      if (b4 > s && v[b4 - 1] === "\n") b4--;
      var le4 = v.indexOf("\n", b4);
      if (le4 < 0) le4 = v.length;
      var ls4 = v.slice(a4, le4).split("\n");
      var on = ls4
        .filter(function (l) {
          return l.trim();
        })
        .every(function (l) {
          return /^\s*\/\//.test(l);
        });
      var ind4 = Math.min.apply(
        null,
        ls4
          .filter(function (l) {
            return l.trim();
          })
          .map(function (l) {
            return l.match(/^ */)[0].length;
          })
          .concat([999]),
      );
      var o4 = ls4
        .map(function (l) {
          if (!l.trim()) return l;
          return on ? l.replace(/^(\s*)\/\/ ?/, "$1") : l.slice(0, ind4) + "// " + l.slice(ind4);
        })
        .join("\n");
      editText(ta, a4, le4, o4);
      if (s !== en) ta.setSelectionRange(a4, a4 + o4.length);
    }
  },
  true,
);
document.addEventListener("input", function (e) {
  var ta = e.target;
  if (ta && ta.closest && ta.closest(".cm")) {
    paintEditor(ta);
    followCaret(ta);
    clearError(ta);
  }
});
["keyup", "click"].forEach(function (t) {
  document.addEventListener(t, function (e) {
    var ta = e.target;
    if (ta && ta.closest && ta.closest(".cm") && ta.tagName === "TEXTAREA") followCaret(ta);
  });
});
