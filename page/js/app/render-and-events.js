/* Drawing the current view and moving between views (render, go, openItem), and the page-wide
   click, change, input and key handlers that most buttons use. Part of the app's shared scope:
   course.json sets the order. */
/* ---------- render + events ---------- */
function currentView() {
  var h = location.hash.replace("#", "");
  if (h === "reminders") {
    schedOpen = true;
    return "progress"; // where the schedule is
  }
  return h === "curriculum" || h === "grades" || h === "options" || h === "map" ? h : "control";
}
function render() {
  var v = currentView(),
    el = document.getElementById("view");
  el.innerHTML =
    v === "curriculum"
      ? viewCurriculum()
      : v === "grades"
        ? viewGrades()
        : v === "options"
          ? viewOptions()
          : v === "map"
            ? viewMap()
            : viewControl();
  document.querySelectorAll("[data-tab]").forEach(function (a) {
    if (a.dataset.tab === v) a.setAttribute("aria-current", "page");
    else a.removeAttribute("aria-current");
  });
  highlight(el);
  if (v === "map") requestAnimationFrame(mapDraw);
}
function go(view) {
  if (location.hash === "#" + view) {
    render();
  } else {
    location.hash = "#" + view;
  }
}
function openItem(id) {
  var it = ITEMS.find(function (i) {
    return i.id === id;
  });
  if (!it) return;
  rememberLesson(id);
  openItems.add(it.id);
  openItems.add(it.mod.id);
  PROGRESS.track = it.mod.track;
  if (PROGRESS.lvf && PROGRESS.lvf !== it.lv) PROGRESS.lvf = 0;
  go("curriculum");
  setTimeout(function () {
    var el = document.querySelector('[data-item="' + id + '"]');
    if (!el) return;
    el.scrollIntoView({ block: "start" });
    if (!el.contains(document.activeElement)) focusFirst([el.querySelector("summary")]);
  }, 60);
}
// Redraw only the lesson an exercise is in: its editors and the keyboard focus stay as they are.
function refreshExercise(eid) {
  var info = exInfo(eid);
  if (info) refreshItem(info.it.id);
  else render();
}
function toggleEx(id) {
  if (PROGRESS.ex[id]) {
    delete PROGRESS.ex[id];
    countActivity(-1);
  } else {
    PROGRESS.ex[id] = today();
    countActivity(1);
  }
  save();
  render();
  var el = document.querySelector('input[data-act="ex"][data-id="' + id + '"]');
  if (el) el.focus();
}
function completeItem(id) {
  var it = ITEMS.find(function (i) {
    return i.id === id;
  });
  if (!it) return;
  // Focus mode shows only this lesson: closing it would leave an empty page without its Next lesson button.
  var stay = FOCUS === id;
  if (PROGRESS.done[id]) {
    delete PROGRESS.done[id];
    delete PROGRESS.rev[id];
    countActivity(-1);
  } else {
    PROGRESS.done[id] = today();
    countActivity(1);
    if (it.kind !== "project") {
      PROGRESS.rev[id] = { stage: 0, due: addDays(today(), INTERVALS[0]) };
      toast("Lesson complete. First review is tomorrow.");
    } else {
      toast("Project complete.");
    }
    var nx = stay ? null : resumeItem();
    if (nx) {
      openItems.delete(id);
      openItems.add(nx.id);
      openItems.add(nx.mod.id);
    }
  }
  save();
  render();
  // The button is gone with the closed lesson: go on from the next one.
  var lesson = function (lid) {
    return document.querySelector('details.item[data-item="' + lid + '"] > summary');
  };
  focusFirst([
    stay && PROGRESS.done[id] && document.querySelector('details.item[data-item="' + id + '"] .nextl'),
    document.querySelector('[data-act="complete"][data-id="' + id + '"]'),
    nx && lesson(nx.id),
    lesson(id),
  ]);
}
function reviewItem(id) {
  var r = PROGRESS.rev[id];
  if (!r) return;
  r.stage++;
  if (r.stage >= INTERVALS.length) {
    delete PROGRESS.rev[id];
    toast("Review finished. This lesson is locked in.");
  } else {
    r.due = addDays(today(), INTERVALS[r.stage]);
    toast("Next review in " + INTERVALS[r.stage] + " days.");
  }
  countActivity(1);
  save();
  render();
}
async function saveTextFile(name, text) {
  if (!FILE_SAVER) return;
  try {
    await FILE_SAVER.save({ filename: name, data: text });
    toast("Saved " + name);
  } catch (e) {
    if (e && e.code === "declined") return;
    toast("Could not save the file here.");
  }
}

document.addEventListener("click", function (e) {
  var b = e.target.closest("[data-act]");
  if (!b || b.tagName === "INPUT") return;
  var a = b.dataset.act,
    id = b.dataset.id;
  if (a === "open") openItem(id);
  else if (a === "complete") completeItem(id);
  else if (a === "review") reviewItem(id);
  else if (a === "reviews") go("review");
  else if (a === "tab") go(b.dataset.view);
  else if (a === "sched") {
    schedOpen = !schedOpen;
    go("progress");
    if (schedOpen)
      setTimeout(function () {
        var el = document.getElementById("plan");
        if (el) el.scrollIntoView({ block: "start" });
      }, 40);
  } else if (a === "openmod") {
    openItems.add(id);
    var om = TRACK1_MODULES.find(function (m) {
      return m.id === id;
    });
    if (om) PROGRESS.track = om.track;
    PROGRESS.lvf = 0;
    go("curriculum");
    setTimeout(function () {
      var el = document.querySelector('[data-mod="' + id + '"]');
      if (el) el.scrollIntoView({ block: "start" });
    }, 60);
  } else if (a === "jump") {
    var nx = nextItem();
    if (nx) openItem(nx.id);
    else toast("Nothing left on your study path.");
  } else if (a === "track") {
    PROGRESS.track = b.dataset.v;
    PROGRESS.lvf = 0;
    save();
    render();
    window.scrollTo(0, 0);
  } else if (a === "lvf") {
    PROGRESS.lvf = Number(b.dataset.v) || 0;
    save();
    render();
  } else if (a === "lvgo") {
    var lv = Number(b.dataset.v),
      nx2 = nextItem();
    var pref = nx2 ? nx2.mod.track : "F",
      order = [pref].concat(
        ["F", "A", "P"].filter(function (x) {
          return x !== pref;
        }),
      );
    var undone = function (tr) {
      return ITEMS.some(function (i) {
        return i.mod.track === tr && i.lv === lv && !PROGRESS.done[i.id];
      });
    };
    var has = function (tr) {
      return ITEMS.some(function (i) {
        return i.mod.track === tr && i.lv === lv;
      });
    };
    PROGRESS.track = order.find(undone) || order.find(has) || pref;
    PROGRESS.lvf = lv;
    save();
    go("curriculum");
  } else if (a === "day") {
    var d = Number(b.dataset.day);
    if (PROGRESS.days.includes(d))
      PROGRESS.days = PROGRESS.days.filter(function (x) {
        return x !== d;
      });
    else PROGRESS.days = PROGRESS.days.concat([d]);
    save();
    render();
  } else if (a === "run") doRun(id, "run");
  else if (a === "check") doRun(id, "check");
  else if (a === "tareview") doReview(id);
  else if (a === "ask") doAsk(id);
  else if (a === "askstop") {
    var chs = taChats[id];
    if (chs && chs.ctl) chs.ctl.abort();
  } else if (a === "quizopen") {
    QSTATE[id] = { ans: {}, done: false, open: true };
    refreshQuiz(id);
  } else if (a === "quizretake") {
    QSTATE[id] = { ans: {}, done: false, open: true };
    refreshQuiz(id);
  } else if (a === "quizsubmit") {
    var qs = (QUIZ[id] || []).filter(function (x) {
        return x.pool === "quiz";
      }),
      stq = QSTATE[id];
    if (stq) {
      stq.result = scoreQs(qs, stq.ans);
      stq.done = true;
      PROGRESS.quiz = PROGRESS.quiz || {};
      var pq = PROGRESS.quiz[id];
      PROGRESS.quiz[id] = {
        best: Math.max(stq.result.pct, pq ? pq.best : 0),
        last: stq.result.pct,
        n: (pq ? pq.n : 0) + 1,
        at: today(),
      };
      var missed = rememberMissed(qs, stq.result);
      countActivity(1);
      save();
      refreshQuiz(id);
      toast(
        "Quiz score: " +
          stq.result.pct +
          "%." +
          (missed
            ? " The " + (missed === 1 ? "one" : missed) + " you missed will be in your flashcards tomorrow."
            : ""),
      );
    }
  } else if (a === "openquiz") {
    var qm = modById(id);
    if (qm) {
      PROGRESS.track = qm.track;
      PROGRESS.lvf = 0;
      openItems.add(id);
      QSTATE[id] = QSTATE[id] || { ans: {}, done: false, open: true };
      QSTATE[id].open = true;
      save();
      go("curriculum");
      setTimeout(function () {
        var el = document.querySelector('[data-quiz="' + id + '"]');
        if (el) el.scrollIntoView({ block: "start" });
      }, 80);
    }
  } else if (a === "exam") {
    var cc = COURSES.find(function (c) {
      return c.code === id;
    });
    if (cc) startTest(examDef(cc, b.dataset.v));
  } else if (a === "certexam") startTest(certDef(id, Number(b.dataset.v)));
  else if (a === "examsubmit") submitTest(false);
  else if (a === "examquit") {
    clearInterval(examTick);
    EXAM = null;
    render();
  } else if (a === "examclose") {
    EXAM = null;
    render();
    window.scrollTo(0, 0);
  } else if (a === "conclear") {
    var rc = RUNOUT[id];
    if (rc) {
      rc.con = null;
      var ic = exInfo(id);
      if (ic) refreshItem(ic.it.id);
    }
  } else if (a === "importgo" || a === "importcancel") {
    var ib = document.getElementById("importbox");
    if (ib) ib.hidden = true;
    if (a === "importgo" && pendingImport) {
      applyBackup(pendingImport);
      toast("Progress imported");
    }
    pendingImport = null;
  } else if (a === "resetask" || a === "resetcancel") {
    var rb = document.getElementById("resetbox");
    if (rb) rb.hidden = a === "resetcancel";
  } else if (a === "resetgo") {
    resetProgress();
  } else if (a === "export") {
    if (FILE_SAVER)
      saveTextFile(
        "rust-course-progress-" + today() + ".json",
        JSON.stringify(
          { app: "rust-course", version: 1, exported: new Date().toISOString(), state: PROGRESS, code: CODE },
          null,
          2,
        ),
      );
    else toast("Downloads aren't available in this view.");
  } else if (a === "skel") {
    var sk = PROGRESS.skel || (PROGRESS.skel = {});
    sk[id] = sk[id] == null ? 0 : sk[id] + 1;
    save();
    refreshExercise(id);
  } else if (a === "hint") {
    PROGRESS.hint[id] = (PROGRESS.hint[id] || 0) + 1;
    save();
    refreshExercise(id);
  } else if (a === "sol") {
    if (shownSol.has(id)) shownSol.delete(id);
    else {
      shownSol.add(id);
      if (!PROGRESS.peek[id]) {
        PROGRESS.peek[id] = today();
        save();
      }
    }
    refreshExercise(id);
  } else if (a === "steps") {
    stepsGo(id, b.dataset.n);
  } else if (a === "copy") {
    var txt = copyText(b.dataset.key);
    if (navigator.clipboard && navigator.clipboard.writeText) {
      navigator.clipboard.writeText(txt).then(
        function () {
          toast("Copied");
        },
        function () {
          selectCode(b);
        },
      );
    } else selectCode(b);
  } else if (a === "ics") saveTextFile("rust-study.ics", icsText());
  else if (a === "json") saveTextFile("rust-progress.json", JSON.stringify(PROGRESS, null, 2));
  else if (a === "copyics") {
    var ta = document.getElementById("ics-text");
    if (navigator.clipboard && navigator.clipboard.writeText) {
      navigator.clipboard.writeText(ta.value).then(
        function () {
          toast("Copied");
        },
        function () {
          ta.select();
          toast("Select and copy the text");
        },
      );
    } else {
      ta.select();
      toast("Select and copy the text");
    }
  }
});
document.addEventListener("change", function (e) {
  if (e.target && e.target.id === "imp") {
    var f = e.target.files && e.target.files[0];
    if (!f) return;
    f.text()
      .then(askImport)
      .catch(function () {
        toast("That file couldn't be read.");
      });
    e.target.value = "";
    return;
  }
  var el = e.target;
  if (el.dataset && el.dataset.act === "ex") {
    toggleEx(el.dataset.id);
    return;
  }
  if (el.dataset && el.dataset.q) {
    var stt = el.dataset.q === "exam" ? EXAM : QSTATE[el.dataset.q.replace(/^quiz-/, "")];
    if (!stt || stt.done) return;
    var qi = Number(el.dataset.i),
      qj = Number(el.dataset.j);
    if (el.type === "radio") stt.ans[qi] = [qj];
    else {
      var cur = (stt.ans[qi] || []).filter(function (x) {
        return x !== qj;
      });
      if (el.checked) cur.push(qj);
      stt.ans[qi] = cur;
      if (!cur.length) delete stt.ans[qi];
    }
    var cnt = document.getElementById("exam-count");
    if (cnt && EXAM) cnt.textContent = Object.keys(EXAM.ans).length + " of " + EXAM.qs.length + " answered";
    return;
  }
  if (el.id === "set-time" && /^\d\d:\d\d$/.test(el.value)) {
    PROGRESS.time = el.value;
    save();
    render();
  } else if (el.id === "set-min") {
    var n = Math.max(15, Math.min(480, Math.round(Number(el.value) || 90)));
    PROGRESS.minutes = n;
    save();
    render();
  } else if (el.id === "set-start" && el.value) {
    PROGRESS.startDate = el.value;
    save();
    render();
  } else if (el.id === "set-path") {
    PROGRESS.path = el.value;
    var nx = nextItem();
    if (nx) PROGRESS.track = nx.mod.track;
    save();
    render();
  }
});
// Opening a lesson, or working in it, makes it the one Continue returns to. Closing it doesn't. (Not the
// toggle event: every redraw fires that for each lesson it draws open.)
function noticeLesson(e) {
  var lesson = e.target.closest && e.target.closest("details.item[data-item]");
  if (!lesson) return;
  var heading = e.target.closest("summary");
  if (e.type === "click" && lesson.open && heading && heading.parentElement === lesson) return;
  rememberLesson(lesson.dataset.item);
}
document.addEventListener("click", noticeLesson, true);
document.addEventListener("input", noticeLesson, true);
var noteTimer = null;
document.addEventListener("input", function (e) {
  var el = e.target;
  if (e.target && e.target.dataset && e.target.dataset.code) {
    var pl = document.getElementById("pl-" + e.target.dataset.code);
    if (pl)
      pl.href = playUrl(
        GRADE[e.target.dataset.code] ? rsWithTests(e.target.dataset.code, e.target.value) : e.target.value,
      );
  }
  if (el.dataset && el.dataset.code) {
    el.dataset.touched = "1";
    var ce = el.dataset.code,
      cv = el.value;
    clearTimeout(codeTimers["l" + ce]);
    codeTimers["l" + ce] = setTimeout(function () {
      editorSave(ce, cv);
    }, 500);
    return;
  }
  if (el.dataset && el.dataset.stdin) {
    var rs = (RUNOUT[el.dataset.stdin] = RUNOUT[el.dataset.stdin] || {});
    rs.stdin = el.value;
    return;
  }
  if (el.dataset && el.dataset.note) {
    var id = el.dataset.note,
      val = el.value;
    clearTimeout(noteTimer);
    noteTimer = setTimeout(function () {
      if (val.trim()) PROGRESS.notes[id] = val;
      else delete PROGRESS.notes[id];
      save();
    }, 600);
  }
});
document.addEventListener(
  "toggle",
  function (e) {
    var d = e.target;
    if (!(d instanceof HTMLDetailsElement)) return;
    var id = d.dataset.item || d.dataset.mod;
    if (!id) return;
    if (d.open) {
      openItems.add(id);
      if (d.dataset.item) {
        var body = d.querySelector(".ibody");
        if (body && !body.firstChild) {
          var it = ITEMS.find(function (i) {
            return i.id === id;
          });
          if (it) {
            body.innerHTML = itemBody(it);
            it.ex.forEach(function (x) {
              codeLoadRemote(x.id, document.getElementById("ed-" + x.id));
            });
          }
        }
      }
      highlight(d);
    } else openItems.delete(id);
  },
  true,
);
function selectCode(b) {
  var pre = b.closest(".code").querySelector("pre");
  try {
    var r = document.createRange();
    r.selectNodeContents(pre);
    var s = window.getSelection();
    s.removeAllRanges();
    s.addRange(r);
    toast("Selected. Press Ctrl+C or Cmd+C to copy.");
  } catch (e) {
    toast("Select the code to copy it.");
  }
}
function refreshQuiz(mid) {
  var sec = document.querySelector('[data-quiz="' + mid + '"]'),
    m = modById(mid);
  if (sec && m) {
    var y = window.scrollY;
    var tmp = document.createElement("div");
    tmp.innerHTML = quizBlock(m);
    sec.replaceWith(tmp.firstChild);
    highlight(document.querySelector('[data-quiz="' + mid + '"]'));
    window.scrollTo(0, y);
  } else render();
}
document.addEventListener("keydown", function (e) {
  var el = e.target;
  if (!el || !el.dataset) return;
  if (el.dataset.code) {
    if (e.key === "Tab" && !e.shiftKey && tabLeaves !== el) {
      e.preventDefault();
      var s0 = el.selectionStart,
        s1 = el.selectionEnd;
      el.value = el.value.slice(0, s0) + "    " + el.value.slice(s1);
      el.selectionStart = el.selectionEnd = s0 + 4;
      el.dispatchEvent(new Event("input", { bubbles: true }));
    } else if (e.key === "Enter" && (e.ctrlKey || e.metaKey)) {
      e.preventDefault();
      if (e.shiftKey && GRADE[el.dataset.code] && RSG.ok) {
        doRun(el.dataset.code, "check");
      } else if (document.querySelector('[data-act="run"][data-id="' + el.dataset.code + '"]')) {
        if (!(RUNOUT[el.dataset.code] || {}).busy) doRun(el.dataset.code, "run");
      } else {
        var pl = document.getElementById("pl-" + el.dataset.code);
        if (pl) window.open(pl.href, "_blank", "noopener");
      }
    }
  } else if (el.dataset.ask && e.key === "Enter" && (e.ctrlKey || e.metaKey)) {
    e.preventDefault();
    doAsk(el.dataset.ask);
  }
});
window.addEventListener("hashchange", function () {
  render();
  window.scrollTo(0, 0);
});
