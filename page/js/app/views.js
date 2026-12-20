/* The main views and the blocks a lesson is made of: the home view with this week's panel, the
   curriculum, and inside a lesson its examples, hints, code skeletons, quick-check summary and
   recaps. Part of the app's shared scope: course.json sets the order. */
/* ---------- views ---------- */
function progressBar(p) {
  return '<div class="bar"><i style="width:' + Math.max(0, Math.min(100, p)) + '%"></i></div>';
}

function exTag(e) {
  if (!PROGRESS.ex[e.id]) return "";
  return PROGRESS.peek[e.id]
    ? '<span class="tag peek">used solution</span>'
    : '<span class="tag ok">solved unaided</span>';
}
/* SKEL:BEGIN */
function skelLine(l, lang) {
  var m = /^(\s*)(.*?)\s*$/.exec(l),
    ind = m[1],
    s = m[2],
    B = "___",
    r;
  if (!s || /^(#|\/\/)/.test(s)) return l;
  s = s.replace(lang === "rust" ? /\s+\/\/.*$/ : /\s+#(?![^"']*["']\s*[),]).*$/, "");
  if (lang === "rust") {
    if (
      (r = /^(.*?=>\s*|.*?=\s*)(match|if|while)\s+.+?(\s*\{)$/.exec(s)) &&
      !/^(for|if|while|match)\b/.test(s)
    )
      return ind + r[1] + r[2] + " " + B + r[3];
    if ((r = /^(let\s+.+?=\s*).+?(\s+else\s*\{)$/.exec(s))) return ind + r[1] + B + r[2];
    if (
      /^(pub(\([^)]*\))?\s+)?(fn|struct|enum|impl|trait|mod|use|type|const|static)\b/.test(s) &&
      !/^(pub\s+)?(const|static)\b.*=/.test(s)
    )
      return l;
    if (/^#\[|^[{}()\];,]+$|^\}\s*else\s*\{$|^loop\s*\{$|^else\s*\{$/.test(s)) return l;
    if (/^(pub\s+)?\w+\s*:\s*[^=]+,$/.test(s)) return l;
    if ((r = /^(for\s+.+?\s+in\s+)(.+?)(\s*\{)$/.exec(s))) return ind + r[1] + B + r[3];
    if ((r = /^((?:\}\s*else\s+)?(?:if|while|match)(?:\s+let\s+.+?=)?\s+)(.+?)(\s*\{)$/.exec(s)))
      return ind + r[1] + B + r[3];
    if ((r = /^((?:pub\s+)?(?:let|const|static)\s+(?:mut\s+)?[^=]+?=\s*)(.+?)(;?)$/.exec(s)))
      return ind + r[1] + B + r[3];
    if ((r = /^(.+?=>\s*)(.+?)(,?)$/.exec(s))) return ind + r[1] + (/\{$/.test(r[2]) ? "{" : B) + r[3];
    if ((r = /^([\w.[\]*]+\s*(?:[-+*/%]?=)\s*)(.+?)(;?)$/.exec(s)) && !/==/.test(r[1]))
      return ind + r[1] + B + r[3];
    if ((r = /^(return\s+)(.+?)(;?)$/.exec(s))) return ind + r[1] + B + r[3];
    if ((r = /^([\w:]+!?\()(.*)(\);?)$/.exec(s))) return ind + r[1] + B + r[3];
    return ind + B + (/;$/.test(s) ? ";" : "");
  }
  if (/^(def|class)\s/.test(s) || /^(import|from)\s/.test(s) || /^@/.test(s)) return l;
  if (/^(else|try|finally)\s*:$/.test(s)) return l;
  if (/^except\b.*:$/.test(s)) return l;
  if ((r = /^(for\s+.+?\s+in\s+)(.+?)(:)$/.exec(s))) return ind + r[1] + B + r[3];
  if ((r = /^((?:if|elif|while|with)\s+)(.+?)(:)$/.exec(s))) return ind + r[1] + B + r[3];
  if ((r = /^(return\s+|yield\s+|raise\s+|assert\s+)(.+)$/.exec(s))) return ind + r[1] + B;
  if ((r = /^([\w.,\s[\]]+?\s*(?:[-+*/%]|\/\/|\*\*)?=\s*)(.+)$/.exec(s)) && !/==/.test(r[1]))
    return ind + r[1] + B;
  if ((r = /^([\w.]+\()(.*)(\))$/.exec(s))) return ind + r[1] + B + r[3];
  return ind + B;
}
function skelBlock(e, c) {
  var sk = PROGRESS.skel && PROGRESS.skel[e.id];
  if (sk == null) return "";
  var lines = String(c.solution || "")
      .replace(/\s+$/, "")
      .split("\n"),
    lang = c.lang === "rust" ? "rust" : "python";
  var real = lines
    .map(function (l, k) {
      return { k: k, same: !l.trim() || skelLine(l, lang) === l };
    })
    .filter(function (x) {
      return !x.same;
    });
  var shown = Math.min(sk, real.length),
    upto = shown ? real[shown - 1].k : -1;
  var txt = lines
    .map(function (l, k) {
      return k <= upto ? l : skelLine(l, lang);
    })
    .join("\n");
  var cls = (typeof LANG !== "undefined" && LANG[lang]) || lang;
  return (
    '<div class="skel"><h4>The shape of the answer</h4><p class="note">Each <code>___</code> is a part for you to fill in. Reveal one line at a time only if you need to.</p>' +
    '<div class="code"><pre><code class="language-' +
    cls +
    '">' +
    esc(txt) +
    "</code></pre></div>" +
    (shown < real.length
      ? '<div class="row"><button type="button" class="btn small" data-act="skel" data-id="' +
        e.id +
        '">Reveal the next line (' +
        (shown + 1) +
        " of " +
        real.length +
        ")</button></div>"
      : '<p class="note">That is the whole answer. Type it in yourself rather than copying: it sticks better.</p>') +
    "</div>"
  );
}
/* SKEL:END */
function exHelp(i, e) {
  var c = exerciseContent(i.id, e.id);
  if (!c) return "";
  var hs = c.hints || [],
    n = Math.min(PROGRESS.hint[e.id] || 0, hs.length),
    out = '<div class="help">';
  if (n)
    out +=
      '<ol class="hints">' +
      hs
        .slice(0, n)
        .map(function (h, k) {
          return "<li><b>Hint " + (k + 1) + "</b>" + esc(h) + "</li>";
        })
        .join("") +
      "</ol>";
  var open = shownSol.has(e.id);
  out += '<div class="row">';
  if (n < hs.length)
    out +=
      '<button type="button" class="btn small" data-act="hint" data-id="' +
      e.id +
      '">' +
      (n ? "Next hint" : "Show a hint") +
      " (" +
      (n + 1) +
      " of " +
      hs.length +
      ")</button>";
  if (n >= hs.length && !(PROGRESS.skel && PROGRESS.skel[e.id] != null) && c.solution)
    out +=
      '<button type="button" class="btn small" data-act="skel" data-id="' +
      e.id +
      '">Show the shape of the answer</button>';
  out +=
    '<button type="button" class="btn small" data-act="sol" data-id="' +
    e.id +
    '" aria-expanded="' +
    open +
    '">' +
    (open ? "Hide solution" : PROGRESS.peek[e.id] ? "Show solution again" : "Show solution") +
    "</button></div>";
  out += skelBlock(e, c);
  if (open) {
    out +=
      '<div class="sol"><h4>Solution</h4>' +
      codeBlock(c.solution, c.lang, "ex|" + i.id + "|" + e.id, c.lang) +
      (c.explain ? '<p class="why">' + esc(c.explain) + "</p>" : "") +
      "</div>";
  }
  return out + "</div>";
}
/* TRYLOCK:BEGIN */
function tryLocked(key, x) {
  return tryBlock(key, x)
    ? '<p class="note try-locked">&#128274; Try it opens once you answer the quick check below, so running the code doesn\'t give the answer away.</p>'
    : "";
}
/* TRYLOCK:END */
function exampleBlock(i) {
  var c = lessonContent(i.id);
  if (!c || !c.example) return "";
  var x = c.example;
  return (
    '<section class="eg"><h4>Worked example' +
    (DEEP[i.id] ? " 1" : "") +
    "</h4>" +
    (x.title ? '<p class="egt">' + esc(x.title) + "</p>" : "") +
    codeBlock(x.code, x.lang, "eg|" + i.id, x.lang) +
    (x.lang === "rust" && !/^\s*\/\/ --- /m.test(x.code)
      ? '<div class="row"><a class="btn small" href="' +
        esc(playUrl(x.code)) +
        '" target="_blank" rel="noopener">Open example in Rust Playground</a></div>'
      : "") +
    stepsBlock("eg|" + i.id, x) +
    (outHidden(i.id) ? tryLocked("eg|" + i.id, x) : tryBlock("eg|" + i.id, x)) +
    (x.output
      ? outHidden(i.id)
        ? '<div class="out hidout"><h4 style="margin-bottom:4px">Output</h4><p class="note">Hidden until you answer the quick check below. <button type="button" class="linkbtn" data-act="showout" data-id="' +
          i.id +
          '">Show it now</button></p></div>'
        : '<div class="out"><h4 style="margin-bottom:4px">' +
          (x.sample ? "Sample output" : "Output") +
          "</h4><pre>" +
          esc(x.output) +
          "</pre></div>"
      : "") +
    (x.note ? '<p class="note">' + esc(x.note) + "</p>" : "") +
    "</section>"
  );
}
function exChecks(i, mini) {
  return i.ex
    .map(function (e) {
      return (
        '<li><label class="chk"><input type="checkbox" data-act="ex" data-id="' +
        e.id +
        '"' +
        (PROGRESS.ex[e.id] ? " checked" : "") +
        "><span><b>" +
        esc(e.t) +
        "</b>" +
        (mini ? "" : exTag(e)) +
        "</span></label>" +
        (mini
          ? ""
          : promptHtml(e.p) +
            (REVIEW[e.id] ? reviewBanner(e) : exHelp(i, e)) +
            checklistBlock(i, e) +
            editorBlock(i, e)) +
        "</li>"
      );
    })
    .join("");
}
function bookLabel(m) {
  if (m.track === "P")
    return (m.id.charAt(0) === "q" ? "QA and security" : "Web and systems") + " portfolio project";
  if (m.track === "A") return "roadmap.sh topic";
  return "Book chapter " + m.book;
}
function recapBlock(m) {
  var r = RECAP[m.id];
  if (!r) return "";
  var isProj = m.id.charAt(0) === "p" || m.track === "P";
  var out = '<section class="recap"><h3>' + (isProj ? "Project recap" : "Chapter recap") + "</h3>";
  if (r.summary && r.summary.length)
    out +=
      '<ul class="rsum">' +
      r.summary
        .map(function (s) {
          return "<li>" + esc(s) + "</li>";
        })
        .join("") +
      "</ul>";
  if (r.functions && r.functions.length) {
    out +=
      '<h4 class="lbl">' +
      (isProj ? "Tools used" : "New in this chapter") +
      '</h4><div class="ftab"><table><tbody>' +
      r.functions
        .map(function (f) {
          return "<tr><td><code>" + esc(f[0]) + "</code></td><td>" + esc(f[1] || "") + "</td></tr>";
        })
        .join("") +
      "</tbody></table></div>";
  }
  if (r.explore && r.explore.length)
    out +=
      '<h4 class="lbl">Further exploration</h4><ul class="rsum">' +
      r.explore
        .map(function (s) {
          return "<li>" + esc(s) + "</li>";
        })
        .join("") +
      "</ul>";
  if (r.repo || (r.cv && r.cv.length)) {
    out +=
      '<div class="cvbox"><h4 class="lbl">For your GitHub and CV</h4>' +
      (r.repo ? "<p>Suggested repository: <code>github.com/your-name/" + esc(r.repo) + "</code></p>" : "") +
      (r.cv && r.cv.length
        ? '<ul class="rsum">' +
          r.cv
            .map(function (c) {
              return "<li>" + esc(c) + "</li>";
            })
            .join("") +
          '</ul><div class="row"><button type="button" class="btn small" data-act="copy" data-key="cv|' +
          m.id +
          '">Copy CV bullets</button><span class="note">Replace the bracketed numbers with your own results.</span></div>'
        : "") +
      "</div>";
  }
  if (r.next) out += '<p class="rnext"><b>What now?</b> ' + esc(r.next) + "</p>";
  return out + "</section>";
}
function unaided() {
  var n = 0,
    t = 0;
  ITEMS.forEach(function (i) {
    i.ex.forEach(function (e) {
      if (PROGRESS.ex[e.id]) {
        t++;
        if (!PROGRESS.peek[e.id]) n++;
      }
    });
  });
  return { n: n, t: t };
}

function weekPanel() {
  var t = today(),
    dow = (parse(t).getDay() + 6) % 7,
    mon = addDays(t, -dow),
    sun = addDays(mon, 6);
  var cells = "",
    planned = 0,
    sessions = 0,
    items = 0,
    lastItems = 0;
  for (var k = 0; k < 7; k++) {
    var d = addDays(mon, k),
      wd = parse(d).getDay(),
      pl = PROGRESS.days.includes(wd),
      c = PROGRESS.log[d] || 0;
    if (pl) planned++;
    if (c) {
      sessions++;
      items += c;
    }
    var st = c
      ? "done"
      : d > t
        ? pl
          ? "up"
          : "rest"
        : d === t
          ? pl
            ? "today"
            : "rest"
          : pl
            ? "missed"
            : "rest";
    var tip = {
      done: c + (c === 1 ? " item" : " items") + " logged",
      up: "Study day ahead",
      rest: "Rest day",
      today: "Study day today, nothing logged yet",
      missed: "Study day missed",
    }[st];
    cells +=
      '<li class="wd ' +
      st +
      '" title="' +
      esc(fmtDate(d) + ": " + tip) +
      '"><span>' +
      DAYS_SHORT[wd].charAt(0) +
      "</span><i></i></li>";
  }
  for (var j = 1; j <= 7; j++) lastItems += PROGRESS.log[addDays(mon, -j)] || 0;
  var mins = ITEMS.filter(function (i) {
    var d = PROGRESS.done[i.id];
    return d && d >= mon && d <= sun;
  }).reduce(function (a, i) {
    return a + i.min;
  }, 0);
  var cmp = lastItems
    ? items >= lastItems
      ? "Up from " + lastItems + " last week"
      : "Last week: " + lastItems
    : "";
  return (
    '<section class="panel week" aria-label="This week"><div class="wk-h"><h2>This week</h2><ol class="wdays">' +
    cells +
    "</ol></div>" +
    '<dl class="wk-s"><div><dt>Sessions</dt><dd>' +
    sessions +
    " <small>of " +
    planned +
    " planned</small></dd></div>" +
    "<div><dt>Lesson time completed</dt><dd>" +
    fmtMin(mins) +
    "</dd></div>" +
    "<div><dt>Items finished</dt><dd>" +
    items +
    (cmp ? " <small>" + esc(cmp) + "</small>" : "") +
    "</dd></div></dl></section>"
  );
}

function viewControl() {
  var t = today(),
    st = stats(),
    next = nextItem();
  var due = dueReviews(),
    streak = calcStreak(),
    proj = projection(),
    ahead = sessionsAhead();
  var doy = Math.floor((parse(t) - new Date(parse(t).getFullYear(), 0, 0)) / 864e5);
  var zen = ZEN[doy % ZEN.length];
  var rem = reminders()
    .map(function (r) {
      return (
        '<li data-k="' +
        r.k +
        '"><div><b>' +
        esc(r.h) +
        "</b><span>" +
        esc(r.p) +
        "</span></div>" +
        (r.a
          ? '<button class="btn small" data-act="' +
            r.a.act +
            '"' +
            (r.a.id ? ' data-id="' + esc(r.a.id) + '"' : "") +
            (r.a.view ? ' data-view="' + r.a.view + '"' : "") +
            ">" +
            esc(r.a.label) +
            "</button>"
          : "") +
        "</li>"
      );
    })
    .join("");
  var nextHtml;
  if (next) {
    nextHtml =
      '<article class="panel next"><p class="eyebrow">Up next &middot; ' +
      esc(trackName(next.mod.track)) +
      " &middot; " +
      esc(next.mod.t) +
      "</p><h2>" +
      esc(next.id + " " + next.t) +
      '</h2><div class="row" style="margin-bottom:8px">' +
      lvDots(next.lv, true) +
      '<span class="muted mono" style="font-size:.78rem">' +
      esc(bookLabel(next.mod)) +
      '</span></div><p class="learn">' +
      esc(next.learn) +
      '</p><ul class="mini">' +
      exChecks(next, true) +
      '</ul><div class="row"><button class="btn primary" data-act="open" data-id="' +
      esc(next.id) +
      '">Open lesson</button><span class="muted mono">' +
      fmtMin(next.min) +
      " &middot; " +
      exDone(next) +
      "/" +
      next.ex.length +
      " exercises</span></div></article>";
  } else {
    nextHtml =
      '<article class="panel next"><p class="eyebrow">All done</p><h2>You finished your path</h2><p class="learn">' +
      (PROGRESS.path === "F"
        ? "Switch your study path to include Track 2 to keep going."
        : "Build something new, keep your reviews going, and teach one topic to someone else.") +
      "</p></article>";
  }
  var revHtml = due.length
    ? '<ul class="revs">' +
      due
        .map(function (x) {
          var it = ITEMS.find(function (i) {
              return i.id === x.id;
            }),
            late = diffDays(t, x.r.due);
          return (
            "<li><div><b>" +
            esc(it.id + " " + it.t) +
            '</b><br><span class="muted" style="font-size:.88rem">Rebuild &ldquo;' +
            esc(it.ex[0].t) +
            "&rdquo; from a blank file, then skim your notes.</span>" +
            (late > 0
              ? '<br><span class="late">' + late + (late === 1 ? " day" : " days") + " overdue</span>"
              : "") +
            '</div><div class="row">' +
            revStartBtn(it) +
            '<button class="btn small" data-act="review" data-id="' +
            esc(it.id) +
            '">Reviewed</button></div></li>'
          );
        })
        .join("") +
      "</ul>"
    : '<p class="muted" style="margin-top:8px">Nothing due. A review appears a day after you complete a lesson, then again after 3, 7, 14 and 30 days.</p>';
  var showTrack = next ? next.mod.track : PROGRESS.path === "A" ? "A" : "F";
  var mods = TRACK1_MODULES.filter(function (m) {
    return m.track === showTrack;
  })
    .map(function (m) {
      var d = m.items.filter(function (i) {
          return PROGRESS.done[i.id];
        }).length,
        p = Math.round((d / m.items.length) * 100);
      var mp = modPoints(m);
      return (
        '<li><button data-act="openmod" data-id="' +
        m.id +
        '"><span class="n">' +
        m.n +
        "</span><span>" +
        esc(m.t) +
        '</span><span class="c">' +
        d +
        "/" +
        m.items.length +
        " &middot; " +
        mp.got +
        " pts</span>" +
        progressBar(p) +
        "</button></li>"
      );
    })
    .join("");
  var paceTxt =
    ahead >= 0.5
      ? "Ahead of plan by about " + Math.round(ahead * 2) / 2 + " sessions."
      : ahead <= -0.5
        ? "Behind plan by about " + Math.round(-ahead * 2) / 2 + " sessions."
        : "On plan.";
  var pathSel =
    '<div class="field"><label for="set-path">Study path</label><select id="set-path">' +
    [
      ["FAP", "Tracks 1, 2, then 3"],
      ["FA", "Tracks 1 and 2"],
      ["F", "Track 1 only (Foundations)"],
      ["A", "Track 2 only (Advanced)"],
      ["AP", "Tracks 2 and 3"],
      ["P", "Track 3 only (Portfolio)"],
    ]
      .map(function (o) {
        return (
          '<option value="' +
          o[0] +
          '"' +
          (PROGRESS.path === o[0] ? " selected" : "") +
          ">" +
          o[1] +
          "</option>"
        );
      })
      .join("") +
    "</select></div>";
  var lvRows = "";
  for (var lv = 1; lv <= 5; lv++) {
    var all = ITEMS.filter(function (i) {
        return i.lv === lv;
      }),
      dn = all.filter(function (i) {
        return PROGRESS.done[i.id];
      }).length;
    var parts = [
      ["F", "Track 1"],
      ["A", "Track 2"],
      ["P", "Track 3"],
    ]
      .map(function (t) {
        var n = all.filter(inTrack(t[0])).length;
        return n ? n + " in " + t[1] : "";
      })
      .filter(Boolean)
      .join(", ");
    lvRows +=
      '<li><button data-act="lvgo" data-v="' +
      lv +
      '"><span class="lvh">' +
      lvDots(lv, true) +
      '<span class="c">' +
      dn +
      "/" +
      all.length +
      "</span></span>" +
      progressBar(all.length ? (dn / all.length) * 100 : 0) +
      '<span class="lvd">' +
      esc(LEVEL_DESC[lv]) +
      ". " +
      parts +
      ".</span></button></li>";
  }
  var curLv = next ? next.lv : 0;
  return (
    '<div class="head"><div><p class="eyebrow">' +
    esc(fmtDateLong(t)) +
    '</p><h1>Today</h1></div><p class="zen">&ldquo;' +
    esc(zen) +
    "&rdquo;<small>Rust tip of the day</small></p></div>" +
    '<dl class="stats"><div><dt>GPA</dt><dd>' +
    (function () {
      var g = gpa();
      return g.gpa != null ? g.gpa.toFixed(2) : "\u2014";
    })() +
    "</dd></div><div><dt>Streak</dt><dd>" +
    streak +
    (streak === 1 ? " day" : " days") +
    "</dd></div><div><dt>Items done</dt><dd>" +
    st.done +
    " / " +
    st.total +
    "</dd></div><div><dt>Current level</dt><dd>" +
    (curLv ? curLv + " &middot; " + LEVELS[curLv] : "Done") +
    "</dd></div><div><dt>Projected finish</dt><dd>" +
    (proj ? esc(fmtFinish(proj)) : next ? "Set a schedule" : "Done") +
    "</dd></div></dl>" +
    weekPanel() +
    weeklyReport() +
    '<div class="cols"><div class="stack">' +
    (rem
      ? '<section class="panel remp"><h2>Needs attention</h2><ul class="rem">' + rem + "</ul></section>"
      : "") +
    nextHtml +
    planPanel() +
    '<section class="panel" id="reviews"><h2>Reviews due</h2>' +
    revHtml +
    "</section>" +
    fcPanel() +
    mistakesPanel() +
    '<section class="panel"><h2>Difficulty</h2><p class="note">Every lesson is rated from 1 to 5. Pick a level to see its lessons.</p><ul class="lvlist">' +
    lvRows +
    "</ul></section></div>" +
    '<div class="stack"><section class="panel"><div class="row" style="justify-content:space-between;align-items:flex-start"><div><p class="eyebrow">Your path</p><p class="big">' +
    st.pct +
    "%</p></div>" +
    pathSel +
    '</div><div style="margin-top:10px">' +
    progressBar(st.pct) +
    '</div><p class="note" style="margin-top:8px">' +
    fmtMin(st.doneMin) +
    " of " +
    fmtMin(st.totalMin) +
    ". " +
    esc(paceTxt) +
    (function () {
      var u = unaided();
      return u.t ? " " + u.n + " of " + u.t + " exercises solved without opening the solution." : "";
    })() +
    '</p><p class="eyebrow" style="margin-top:14px">' +
    esc(trackName(showTrack)) +
    '</p><ul class="mods">' +
    mods +
    "</ul></section>" +
    "</div></div>"
  );
}

function itemBody(i) {
  var ed = exDone(i),
    all = ed === i.ex.length;
  var btn = PROGRESS.done[i.id]
    ? '<button class="btn" data-act="complete" data-id="' +
      i.id +
      '">Mark as not done</button><span class="note">Completed ' +
      esc(fmtDate(PROGRESS.done[i.id])) +
      "</span>"
    : '<button class="btn' +
      (all ? " primary" : "") +
      '" data-act="complete" data-id="' +
      i.id +
      '">' +
      (all ? "All exercises done. Mark complete" : "Mark complete") +
      "</button>";
  return (
    '<div class="row">' +
    lvDots(i.lv, true) +
    '<span class="note">' +
    esc(LEVEL_DESC[i.lv]) +
    '</span><button type="button" class="linkbtn focusbtn" data-act="focus" data-id="' +
    i.id +
    '">' +
    (FOCUS === i.id ? "Leave focus mode" : "Focus mode") +
    '</button></div><p class="muted">' +
    esc(i.learn) +
    "</p>" +
    deepIntro(i) +
    exampleBlock(i) +
    quickChecks(i) +
    deepExamples(i) +
    deepOutro(i) +
    '<h4 class="lbl" style="margin:0">Exercises</h4><ol class="exlist" style="list-style:none;margin:0;padding:0">' +
    exChecks(i, false) +
    "</ol>" +
    askBlock(i) +
    '<label class="nlabel"><span class="lbl">Notes</span><textarea data-note="' +
    i.id +
    '" placeholder="What tripped you up? What would you tell yourself next time?">' +
    esc(PROGRESS.notes[i.id] || "") +
    "</textarea></label>" +
    '<div class="row endrow">' +
    btn +
    nextLessonBtn(i) +
    "</div>"
  );
}
var TRACK_INTRO = {
  F: "Follows The Rust Programming Language chapter by chapter (the official book, printed as the 3rd edition and covering the Rust 2024 edition), from installing Rust to the final multithreaded web server. Every lesson ends with an autograded practice problem written as a specification, every chapter ends with a recap, and chapters 2, 12 and 21 are the book's projects.",
  P: "Six projects to publish on GitHub and list on your CV: three QA and security tools that build on your testing background, and three web and systems projects. Each ends with tests, CI, a README and CV bullets with a suggested repository name. They assume Track 1 and Track 2 up to A10.",
  A: "The roadmap.sh/rust curriculum: the standard collections, ownership and lifetimes in depth, error design, traits and type-level programming, Cargo and docs, concurrency and atomics, async with Tokio, macros, testing and profiling, and the crate ecosystem. It fits best after Track 1 chapter 16. Module A01 is a fast review you can use as a self-test, and A13 turns it all into job-ready evidence: CI, Rust inside Python, the testing toolbox, flaky tests and interview practice.",
};
function viewCurriculum() {
  var tr = ["F", "A", "P"].indexOf(PROGRESS.track) >= 0 ? PROGRESS.track : "F",
    lf = PROGRESS.lvf || 0;
  var trItems = ITEMS.filter(inTrack(tr));
  var trMin = trItems.reduce(function (a, i) {
    return a + i.min;
  }, 0);
  var shown = 0;
  var mods = TRACK1_MODULES.filter(function (m) {
    return m.track === tr;
  })
    .map(function (m) {
      var vis = m.items.filter(function (i) {
        return !lf || i.lv === lf;
      });
      if (!vis.length) return "";
      shown += vis.length;
      var d = m.items.filter(function (i) {
          return PROGRESS.done[i.id];
        }).length,
        p = Math.round((d / m.items.length) * 100),
        mp = modPoints(m);
      var res = m.res
        .map(function (r) {
          return '<a href="' + esc(r[1]) + '" target="_blank" rel="noopener">' + esc(r[0]) + "</a>";
        })
        .join("");
      var isOpen = openItems.has(m.id) || !!lf;
      var items = vis
        .map(function (i) {
          var ed = exDone(i),
            state = PROGRESS.done[i.id] ? "done" : ed ? "part" : "todo";
          var io = openItems.has(i.id);
          return (
            '<details class="item' +
            (i.kind === "project" ? " proj" : "") +
            '" data-item="' +
            i.id +
            '"' +
            (io ? " open" : "") +
            '><summary><span class="dot ' +
            state +
            '"></span><span class="iid">' +
            i.id +
            '</span><span class="ttl" role="heading" aria-level="3">' +
            esc(i.t) +
            '</span><span class="imeta">' +
            lvDots(i.lv, false) +
            "<span>" +
            fmtMin(i.min) +
            " &middot; " +
            ed +
            "/" +
            i.ex.length +
            "</span></span></summary>" +
            '<div class="ibody" data-body="' +
            i.id +
            '">' +
            (io ? itemBody(i) : "") +
            "</div></details>"
          );
        })
        .join("");
      return (
        '<details class="mod" data-mod="' +
        m.id +
        '"' +
        (isOpen ? " open" : "") +
        '><summary><span class="mid">' +
        m.n +
        '</span><span class="mt" role="heading" aria-level="2">' +
        esc(m.t) +
        '<span class="bk">' +
        esc(bookLabel(m)) +
        " &middot; " +
        esc(lvRange(m.items)) +
        '</span></span><span class="mp">' +
        d +
        "/" +
        m.items.length +
        '<span class="mpts" title="Points: tests passed, exercises finished and quick checks answered correctly">' +
        mp.got +
        "/" +
        mp.tot +
        " pts</span></span>" +
        progressBar(p) +
        '</summary><div class="modbody"><p class="goal">' +
        esc(m.goal) +
        '</p><p class="ptsline"><b>' +
        mp.got +
        " of " +
        mp.tot +
        ' points</b> &middot; one point per passed test and right quick-check answer, two per finished exercise without tests</p><div class="reading"><span class="lbl">Reading</span>' +
        res +
        "</div>" +
        items +
        (lf ? "" : quizBlock(m) + recapBlock(m)) +
        "</div></details>"
      );
    })
    .join("");
  var seg =
    '<div class="seg" role="group" aria-label="Track">' +
    ["F", "A", "P"]
      .map(function (k) {
        var its = ITEMS.filter(inTrack(k)),
          dn = its.filter(function (i) {
            return PROGRESS.done[i.id];
          }).length;
        return (
          '<button type="button" data-act="track" data-v="' +
          k +
          '" aria-pressed="' +
          (tr === k) +
          '"><b>' +
          esc(trackName(k)) +
          "</b><small>" +
          { F: "The Rust Book", A: "roadmap.sh/rust", P: "GitHub and CV projects" }[k] +
          " &middot; " +
          its.length +
          " lessons &middot; " +
          esc(lvRange(its)) +
          " &middot; " +
          dn +
          " done</small></button>"
        );
      })
      .join("") +
    "</div>";
  var chips =
    '<div class="lvchips" role="group" aria-label="Difficulty filter"><span class="lbl">Difficulty</span>' +
    '<button type="button" data-act="lvf" data-v="0" aria-pressed="' +
    !lf +
    '">All</button>' +
    [1, 2, 3, 4, 5]
      .map(function (lv) {
        var n = trItems.filter(function (i) {
          return i.lv === lv;
        }).length;
        return (
          '<button type="button" data-act="lvf" data-v="' +
          lv +
          '" aria-pressed="' +
          (lf === lv) +
          '"' +
          (n ? "" : " disabled") +
          ">" +
          lvDots(lv, false) +
          "<span>" +
          lv +
          " " +
          LEVELS[lv] +
          '</span><span class="n">' +
          n +
          "</span></button>"
        );
      })
      .join("") +
    "</div>";
  return (
    '<div class="intro"><div><h1>Curriculum</h1><p class="muted">Three tracks and a 1 to 5 difficulty scale. Try each exercise first, open hints one at a time, and open the solution last.</p></div><button class="btn primary" data-act="jump">Jump to next lesson</button></div>' +
    seg +
    '<p class="note trintro">' +
    esc(TRACK_INTRO[tr]) +
    " " +
    trItems.length +
    " lessons, about " +
    Math.round(trMin / 60) +
    " hours.</p>" +
    chips +
    (lf
      ? '<p class="note" style="margin:0 0 12px">Showing ' +
        shown +
        " level " +
        lf +
        " lessons in " +
        esc(trackName(tr)) +
        '. <button type="button" class="linkbtn" data-act="lvf" data-v="0">Show all levels</button></p>'
      : "") +
    (mods || '<p class="muted">No lessons at this level in this track.</p>')
  );
}
