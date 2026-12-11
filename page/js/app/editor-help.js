/* Help around the code editor: text size, finding and marking the line an error points at,
   and comparing an answer with the model answer line by line. Part of the app's shared scope:
   course.json sets the order. */
/* ---------- editor text size ---------- */
var EDITOR_FONT_SIZES = [0.78, 0.85, 0.95, 1.05, 1.15],
  editorFontStep = 1;
try {
  var _f = parseInt(localStorage.getItem("rscc.edfs"), 10);
  if (_f >= 0 && _f < EDITOR_FONT_SIZES.length) editorFontStep = _f;
} catch (e) {}
function applyEditorFontSize() {
  document.documentElement.style.setProperty("--ed-fs", EDITOR_FONT_SIZES[editorFontStep] + "rem");
  editorCharWidth = 0;
}
applyEditorFontSize();

/* ---------- error line ---------- */
var FILE_MARK = /^#\s*-{2,}\s*([\w./-]+\.(?:py|ini|cfg|txt|json|csv|toml|c|h|md))\s*-{2,}\s*$/gm;
function errorText(eid) {
  var r = RUNOUT[eid];
  if (!r) return "";
  if (LASTMODE[eid] !== "check") {
    if (r.con && r.con.err) return r.con.err;
    if (r.err) return r.err;
    return "";
  }
  if (r.err) return r.err;
  if (r.tests) {
    var f = r.tests.find(function (x) {
      return !x.ok && /line \d+/.test(x.msg || "");
    });
    return f ? f.msg : "";
  }
  return "";
}
function errorLine(code, txt) {
  var re = /File "([^"]+)", line (\d+)/g,
    m,
    hit = null,
    marks = [],
    mm;
  FILE_MARK.lastIndex = 0;
  while ((mm = FILE_MARK.exec(code)))
    marks.push({ name: mm[1], idx: mm.index, end: mm.index + mm[0].length });
  var pyMarks = marks.filter(function (x) {
    return /\.py$/.test(x.name);
  });
  while ((m = re.exec(txt))) {
    var file = m[1].split("/").pop(),
      n = +m[2];
    if (m[1].indexOf("/") >= 0 && !/^\/tmp\//.test(m[1])) continue; // a library file, not one of yours
    if (!marks.length) {
      if (file === "solution.py") hit = { file: file, line: n, abs: n };
      continue;
    }
    var mk =
      marks.find(function (x) {
        return x.name === file;
      }) || (file === "solution.py" && pyMarks.length ? pyMarks[pyMarks.length - 1] : null);
    if (!mk) continue;
    var L = code.slice(0, mk.idx).split("\n").length - 1,
      k = (code.slice(mk.end).match(/^\n+/) || [""])[0].length;
    hit = { file: file, line: n, abs: L + k + n };
  }
  return hit;
}
function markError(ta) {
  var eid = ta.dataset.code,
    txt = errorText(eid);
  if (!txt || LASTRUN[eid] == null || LASTRUN[eid] !== ta.value) return;
  var h = errorLine(ta.value, txt);
  if (!h) return;
  var total = ta.value.split("\n").length;
  if (h.abs < 1 || h.abs > total) return;
  var w = ta.closest(".cm"),
    inner = w.querySelector(".cm-inner");
  var bar = document.createElement("div");
  bar.className = "cm-errline";
  bar.style.top = "calc(10px + " + (h.abs - 1) + " * var(--cm-lhpx))";
  inner.insertBefore(bar, inner.firstChild);
  var g = w.querySelector(".cm-gut").children[h.abs - 1];
  if (g) g.classList.add("err");
  var p = document.createElement("p");
  p.className = "errjump";
  p.innerHTML =
    "<span>The error points to line " +
    h.abs +
    (h.file !== "solution.py" ? " (line " + h.line + " of " + esc(h.file) + ")" : "") +
    '.</span> <button type="button" class="linkbtn" data-act="gotoline" data-id="' +
    eid +
    '" data-line="' +
    h.abs +
    '">Go to line ' +
    h.abs +
    "</button>";
  w.insertAdjacentElement("afterend", p);
}
function clearError(ta) {
  var w = ta.closest(".cm");
  if (!w) return;
  w.querySelectorAll(".cm-errline").forEach(function (x) {
    x.remove();
  });
  w.querySelectorAll(".cm-gut .err").forEach(function (x) {
    x.classList.remove("err");
  });
  var n = w.nextElementSibling;
  if (n && n.classList.contains("errjump")) n.remove();
}
function gotoLine(eid, line) {
  var ta = document.getElementById("ed-" + eid);
  if (!ta) return;
  var lines = ta.value.split("\n"),
    a = 0;
  for (var k = 0; k < line - 1 && k < lines.length; k++) a += lines[k].length + 1;
  ta.focus({ preventScroll: true });
  ta.setSelectionRange(a, a + (lines[line - 1] || "").length);
  followCaret(ta);
  ta.closest(".cm").scrollIntoView({ block: "center", behavior: "smooth" });
}

/* ---------- compare with the model answer ---------- */
function canCompare(eid) {
  var info = exInfo(eid),
    c = info && info.c;
  if (!c || !c.solution) return false;
  var r = RUNOUT[eid];
  return (
    shownSol.has(eid) ||
    !!PROGRESS.ex[eid] ||
    !!(
      r &&
      r.tests &&
      r.tests.every(function (x) {
        return x.ok;
      })
    )
  );
}
function codeLines(text, strip) {
  return text
    .replace(/\s+$/, "")
    .split("\n")
    .map(function (l) {
      if (!strip) return l.replace(/\s+$/, "");
      var q = null,
        out = "";
      for (var k = 0; k < l.length; k++) {
        var ch = l[k];
        if (q) {
          if (ch === q && l[k - 1] !== "\\") q = null;
        } else if (ch === "'" || ch === '"') {
          q = ch;
        } else if (ch === "/" && l[k + 1] === "/") {
          break;
        }
        out += ch;
      }
      return out.replace(/\s+$/, "");
    })
    .filter(function (l) {
      return !strip || l.trim();
    });
}
function diffLines(a, b) {
  var n = Math.min(a.length, 400),
    m = Math.min(b.length, 400),
    dp = [];
  for (var i = 0; i <= n; i++) {
    dp.push(new Array(m + 1).fill(0));
  }
  for (i = n - 1; i >= 0; i--)
    for (var j = m - 1; j >= 0; j--)
      dp[i][j] = a[i].trim() === b[j].trim() ? dp[i + 1][j + 1] + 1 : Math.max(dp[i + 1][j], dp[i][j + 1]);
  var out = [];
  i = 0;
  j = 0;
  while (i < n && j < m) {
    if (a[i].trim() === b[j].trim()) {
      out.push(["=", a[i], b[j]]);
      i++;
      j++;
    } else if (dp[i + 1][j] >= dp[i][j + 1]) {
      out.push(["-", a[i], null]);
      i++;
    } else {
      out.push(["+", null, b[j]]);
      j++;
    }
  }
  while (i < n) {
    out.push(["-", a[i++], null]);
  }
  while (j < m) {
    out.push(["+", null, b[j++]]);
  }
  return out;
}
var CMP_STRIP = true;
function compareHtml(eid, mine) {
  var info = exInfo(eid),
    model = info.c.solution;
  var d = diffLines(codeLines(mine, CMP_STRIP), codeLines(model, CMP_STRIP));
  var same = d.filter(function (x) {
      return x[0] === "=";
    }).length,
    only1 = d.filter(function (x) {
      return x[0] === "-";
    }).length,
    only2 = d.filter(function (x) {
      return x[0] === "+";
    }).length;
  // pair removed and added runs side by side
  var rows = [],
    k = 0;
  while (k < d.length) {
    if (d[k][0] === "=") {
      rows.push(d[k]);
      k++;
      continue;
    }
    var L = [],
      R = [];
    while (k < d.length && d[k][0] !== "=") {
      if (d[k][0] === "-") L.push(d[k][1]);
      else R.push(d[k][2]);
      k++;
    }
    for (var z = 0; z < Math.max(L.length, R.length); z++)
      rows.push(["~", L[z] != null ? L[z] : null, R[z] != null ? R[z] : null]);
  }
  function cell(t, cls) {
    return '<td class="' + cls + '">' + (t == null ? "" : "<code>" + hlPython(t) + "</code>") + "</td>";
  }
  var side = rows
    .map(function (r) {
      return (
        "<tr>" +
        (r[0] === "="
          ? cell(r[1], "s") + cell(r[2], "s")
          : cell(r[1], r[1] == null ? "e" : "m") + cell(r[2], r[2] == null ? "e" : "a")) +
        "</tr>"
      );
    })
    .join("");
  var uni = d
    .map(function (r) {
      var t = r[0] === "+" ? r[2] : r[1];
      return (
        '<div class="u ' +
        (r[0] === "=" ? "s" : r[0] === "-" ? "m" : "a") +
        '"><span>' +
        (r[0] === "=" ? " " : r[0] === "-" ? "\u2212" : "+") +
        "</span><code>" +
        hlPython(t) +
        "</code></div>"
      );
    })
    .join("");
  return (
    '<section class="cmp" aria-label="Your code compared with the model answer"><div class="cmp-h"><b>Your code and the model answer</b><span class="note">' +
    same +
    " lines match &middot; " +
    only1 +
    " only in yours &middot; " +
    only2 +
    ' only in the model answer</span><label class="cmp-opt"><input type="checkbox" data-act="cmpstrip"' +
    (CMP_STRIP ? " checked" : "") +
    "> Ignore comments and blank lines</label></div>" +
    '<div class="cmp-side"><table><thead><tr><th>Yours</th><th>Model answer</th></tr></thead><tbody>' +
    side +
    '</tbody></table></div><div class="cmp-uni">' +
    uni +
    '</div><p class="note">Different is not wrong. Look for a simpler step or a built-in you did not know, and keep your version if it is clearer to you.</p></section>'
  );
}
