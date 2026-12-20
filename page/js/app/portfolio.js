/* Portfolio export: the learner's Track 3 projects as a zip they can put on GitHub or show to someone.
   For every Track 3 project with work in it: a README.md with the project's goal, what was built in
   each step, how far each step got (tests passed, checklist, date), the learner's own notes, and
   their code as files beside it. At the top: a README.md that lists the projects, and portfolio.html,
   a single page with everything (no scripts) that prints well or can be hosted as it is.
   Only the learner's own work goes in: steps with no code, or still the starter code, are listed
   as not started. Uses zip(), slug(), FILE_EXTENSIONS and saveTextFile's FILE_SAVER from the app. */
var PF_TRACK = "P";

function pfModules() {
  return TRACK1_MODULES.filter(function (m) {
    return m.track === PF_TRACK;
  });
}
function pfOwnCode(eid) {
  var code = CODE[eid],
    g = GRADE[eid];
  if (code == null || !code.trim()) return null;
  if (g && g.starter && code.trim() === g.starter.trim()) return null;
  return code.replace(/\s*$/, "\n");
}
function pfStep(it, x) {
  var c = exerciseContent(it.id, x.id) || {},
    auto = (PROGRESS.auto || {})[x.id],
    ticks = ((PROGRESS.chk || {})[x.id] || []).length,
    ta = PROGRESS.ta && PROGRESS.ta[x.id],
    status = [];
  if (PROGRESS.ex[x.id]) status.push("finished " + PROGRESS.ex[x.id]);
  if (auto) status.push(auto.p + " of " + auto.t + " tests passed");
  if (ticks) status.push(ticks + " checklist " + (ticks === 1 ? "item" : "items") + " ticked");
  if (ta) status.push("TA review " + ta.score + "%");
  return {
    id: x.id,
    title: x.t,
    prompt: x.p || "",
    lang: c.lang || "text",
    code: pfOwnCode(x.id),
    status: status,
  };
}
function pfProjects() {
  return pfModules()
    .map(function (m) {
      var lessons = m.items.map(function (it) {
        return {
          id: it.id,
          title: it.t,
          learn: it.learn || "",
          notes: ((PROGRESS.notes || {})[it.id] || "").trim(),
          done: PROGRESS.done[it.id] || "",
          steps: it.ex.map(function (x) {
            return pfStep(it, x);
          }),
        };
      });
      var worked = lessons.some(function (l) {
        return (
          l.done ||
          l.notes ||
          l.steps.some(function (s) {
            return s.code || s.status.length;
          })
        );
      });
      var recap = RECAP[m.id] || {};
      return {
        module: m,
        dir: m.n + "-" + slug(m.t),
        kind: bookLabel(m),
        summary: recap.summary || [],
        lessons: lessons,
        worked: worked,
      };
    })
    .filter(function (p) {
      return p.worked;
    });
}
function pfFileName(step) {
  var ext = step.lang === "dockerfile" ? "" : FILE_EXTENSIONS[step.lang] || ".txt";
  return step.lang === "dockerfile"
    ? step.id.replace(/\./g, "_") + "-Dockerfile"
    : step.id.replace(/\./g, "_") + "-" + slug(step.title) + ext;
}
function pfReadme(p) {
  var out = ["# " + p.module.t, "", "_" + p.kind + ", from the " + document.title + "._", ""];
  if (p.summary.length) out.push("## What it does", "", p.summary.map((s) => "- " + s).join("\n"), "");
  p.lessons.forEach(function (l) {
    out.push("## " + l.id + " " + l.title, "");
    if (l.learn) out.push(l.learn, "");
    if (l.done) out.push("Marked done " + l.done + ".", "");
    l.steps.forEach(function (s) {
      out.push("### " + s.title, "");
      out.push(s.status.length ? "Status: " + s.status.join(", ") + "." : "Not started.", "");
      if (s.code) out.push("My code: [" + pfFileName(s) + "](" + pfFileName(s) + ")", "");
    });
    if (l.notes) out.push("### My notes", "", l.notes, "");
  });
  return out.join("\n").replace(/\n{3,}/g, "\n\n");
}
function pfHtml(projects) {
  function e(t) {
    return esc(String(t));
  }
  var body = projects
    .map(function (p) {
      return (
        '<section><h2 id="' +
        e(p.dir) +
        '">' +
        e(p.module.t) +
        '</h2><p class="kind">' +
        e(p.kind) +
        "</p>" +
        (p.summary.length
          ? "<ul>" +
            p.summary
              .map(function (s) {
                return "<li>" + e(s) + "</li>";
              })
              .join("") +
            "</ul>"
          : "") +
        p.lessons
          .map(function (l) {
            return (
              "<h3>" +
              e(l.id + " " + l.title) +
              "</h3>" +
              (l.learn ? "<p>" + e(l.learn) + "</p>" : "") +
              l.steps
                .map(function (s) {
                  return (
                    "<h4>" +
                    e(s.title) +
                    '</h4><p class="status">' +
                    e(s.status.length ? s.status.join(" · ") : "Not started") +
                    "</p>" +
                    (s.code ? "<pre><code>" + e(s.code) + "</code></pre>" : "")
                  );
                })
                .join("") +
              (l.notes ? '<h4>My notes</h4><p class="notes">' + e(l.notes) + "</p>" : "")
            );
          })
          .join("") +
        "</section>"
      );
    })
    .join("");
  var toc = projects
    .map(function (p) {
      return '<li><a href="#' + e(p.dir) + '">' + e(p.module.t) + "</a></li>";
    })
    .join("");
  return (
    '<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>My portfolio</title><style>' +
    "body{font:16px/1.55 system-ui,sans-serif;max-width:860px;margin:2em auto;padding:0 1em;color:#14202e}" +
    "h1{margin-bottom:.2em}h2{margin-top:2em;border-top:2px solid #cad3de;padding-top:1em}h4{margin-bottom:.2em}" +
    ".kind,.status,.date{color:#526074;margin:.2em 0}.notes{white-space:pre-wrap}" +
    "pre{background:#f6f8fb;border:1px solid #cad3de;border-radius:6px;padding:.8em;overflow-x:auto;font-size:.85em}" +
    "@media print{pre{white-space:pre-wrap}h2{break-before:page}}" +
    "<" +
    '/style></head><body><h1>My portfolio</h1><p class="date">Projects from the ' +
    e(document.title) +
    ", exported " +
    e(today()) +
    ".</p><ul>" +
    toc +
    "</ul>" +
    body +
    "</body></html>\n"
  );
}
function portfolioFiles() {
  var projects = pfProjects();
  if (!projects.length) return [];
  var root = "portfolio/",
    files = [];
  projects.forEach(function (p) {
    files.push({ name: root + p.dir + "/README.md", text: pfReadme(p) });
    p.lessons.forEach(function (l) {
      l.steps.forEach(function (s) {
        if (s.code) files.push({ name: root + p.dir + "/" + pfFileName(s), text: s.code });
      });
    });
  });
  var list = projects.map(function (p) {
    return "- [" + p.module.t + "](" + p.dir + "/README.md): " + p.kind;
  });
  files.unshift(
    {
      name: root + "README.md",
      text:
        "# My portfolio\n\nProjects I built in the " +
        document.title +
        ", exported " +
        today() +
        ".\n\n" +
        list.join("\n") +
        "\n\nportfolio.html has everything on one page, ready to print or host.\n",
    },
    { name: root + "portfolio.html", text: pfHtml(projects) },
  );
  return files;
}
async function downloadPortfolio() {
  var files = portfolioFiles();
  if (!files.length) {
    toast("No Track 3 project work yet: write some code in a project first.");
    return;
  }
  if (!FILE_SAVER) {
    toast("Downloads are not available in this view.");
    return;
  }
  try {
    await FILE_SAVER.save({ filename: "portfolio-" + today() + ".zip", data: zip(files) });
    toast("Saved your portfolio: " + (files.length - 2) + " files");
  } catch (err) {
    if (err && err.code === "declined") return;
    toast("Could not save the file here.");
  }
}
function portfolioPanel() {
  var worked = pfProjects().length,
    all = pfModules().length;
  return (
    '<section class="panel" id="pfpanel"><h2>Portfolio</h2><p class="note">' +
    (worked
      ? worked + " of " + all + " Track 3 projects have work in them. "
      : "None of the " + all + " Track 3 projects has work in it yet. ") +
    "The portfolio is a zip with a README for each project, your code, and one web page with everything, ready to put on GitHub or print.</p>" +
    '<div class="row"><button type="button" class="btn small' +
    (worked ? " primary" : "") +
    '" data-act="portfolio"' +
    (worked ? "" : " disabled") +
    ">Download my portfolio (.zip)</button></div></section>"
  );
}
document.addEventListener("click", function (ev) {
  var b = ev.target.closest && ev.target.closest('[data-act="portfolio"]');
  if (b) downloadPortfolio();
});
