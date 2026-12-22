/* Downloads made in the browser: all answers as a zip file (written here, with its own CRC-32),
   and an exercise's tests to run on the learner's own computer. Part of the app's shared scope:
   course.json sets the order. */
/* ---------- download all answers ---------- */
var CRC_TABLE = null;
function crc32(b) {
  if (!CRC_TABLE) {
    CRC_TABLE = new Uint32Array(256);
    for (var n = 0; n < 256; n++) {
      var c = n;
      for (var k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
      CRC_TABLE[n] = c >>> 0;
    }
  }
  var x = 0xffffffff;
  for (var i = 0; i < b.length; i++) x = CRC_TABLE[(x ^ b[i]) & 255] ^ (x >>> 8);
  return (x ^ 0xffffffff) >>> 0;
}
function zip(files) {
  var enc = new TextEncoder(),
    parts = [],
    central = [],
    off = 0,
    now = new Date();
  var dt = ((now.getHours() << 11) | (now.getMinutes() << 5) | (now.getSeconds() >> 1)) & 0xffff,
    dd = (((now.getFullYear() - 1980) << 9) | ((now.getMonth() + 1) << 5) | now.getDate()) & 0xffff;
  files.forEach(function (f) {
    var name = enc.encode(f.name),
      data = enc.encode(f.text),
      crc = crc32(data);
    var h = new DataView(new ArrayBuffer(30));
    h.setUint32(0, 0x04034b50, true);
    h.setUint16(4, 20, true);
    h.setUint16(6, 0x0800, true);
    h.setUint16(8, 0, true);
    h.setUint16(10, dt, true);
    h.setUint16(12, dd, true);
    h.setUint32(14, crc, true);
    h.setUint32(18, data.length, true);
    h.setUint32(22, data.length, true);
    h.setUint16(26, name.length, true);
    h.setUint16(28, 0, true);
    parts.push(new Uint8Array(h.buffer), name, data);
    var c = new DataView(new ArrayBuffer(46));
    c.setUint32(0, 0x02014b50, true);
    c.setUint16(4, 20, true);
    c.setUint16(6, 20, true);
    c.setUint16(8, 0x0800, true);
    c.setUint16(10, 0, true);
    c.setUint16(12, dt, true);
    c.setUint16(14, dd, true);
    c.setUint32(16, crc, true);
    c.setUint32(20, data.length, true);
    c.setUint32(24, data.length, true);
    c.setUint16(28, name.length, true);
    c.setUint32(42, off, true);
    central.push(new Uint8Array(c.buffer), name);
    off += 30 + name.length + data.length;
  });
  var csize = central.reduce(function (a, b) {
      return a + b.length;
    }, 0),
    e = new DataView(new ArrayBuffer(22));
  e.setUint32(0, 0x06054b50, true);
  e.setUint16(8, files.length, true);
  e.setUint16(10, files.length, true);
  e.setUint32(12, csize, true);
  e.setUint32(16, off, true);
  var all = parts.concat(central, [new Uint8Array(e.buffer)]),
    len = all.reduce(function (a, b) {
      return a + b.length;
    }, 0),
    out = new Uint8Array(len),
    p = 0;
  all.forEach(function (b) {
    out.set(b, p);
    p += b.length;
  });
  return out;
}
function slug(t) {
  return (
    t
      .toLowerCase()
      .replace(/[^a-z0-9]+/g, "-")
      .replace(/^-|-$/g, "")
      .slice(0, 40) || "answer"
  );
}
var FILE_EXTENSIONS = {
  rust: ".rs",
  python: ".py",
  pycon: ".py",
  bash: ".sh",
  shell: ".sh",
  markdown: ".md",
  md: ".md",
  text: ".txt",
  yaml: ".yaml",
  toml: ".toml",
  sql: ".sql",
  xml: ".xml",
  ini: ".ini",
  json: ".json",
};
function answerFiles() {
  var files = [],
    list = [];
  ITEMS.forEach(function (it) {
    it.ex.forEach(function (x) {
      var v = CODE[x.id];
      if (v == null || !v.trim()) return;
      var g = GRADE[x.id];
      if (g && g.starter && v.trim() === g.starter.trim()) return;
      var c = exerciseContent(it.id, x.id) || {},
        lang = c.lang || "rust";
      var dir =
        "rust-course-answers/" +
        ({ F: "track1-foundations", A: "track2-advanced", P: "track3-portfolio" }[it.mod.track] || "other") +
        "/" +
        it.mod.n +
        "-" +
        slug(it.mod.t) +
        "/";
      var base = x.id.replace(/\./g, "_") + "-" + slug(x.t),
        marks = [],
        m;
      FILE_MARK.lastIndex = 0;
      while ((m = FILE_MARK.exec(v))) marks.push({ name: m[1], idx: m.index, end: m.index + m[0].length });
      if (marks.length > 1 && (lang === "python" || lang === "pycon")) {
        marks.forEach(function (mk, k) {
          files.push({
            name: dir + base + "/" + mk.name,
            text: v
              .slice(mk.end, k + 1 < marks.length ? marks[k + 1].idx : v.length)
              .replace(/^\n+/, "")
              .replace(/\s*$/, "\n"),
          });
        });
      } else {
        var ext = lang === "dockerfile" ? "" : FILE_EXTENSIONS[lang] || ".txt";
        files.push({
          name: dir + base + (lang === "dockerfile" ? "/Dockerfile" : ext),
          text: (lang === "rust" ? "// " : "# ") + x.id + " " + x.t + "\n" + v.replace(/\s*$/, "\n"),
        });
      }
      list.push("- " + x.id + " " + x.t + (PROGRESS.ex[x.id] ? " (done)" : ""));
    });
  });
  if (files.length)
    files.unshift({
      name: "rust-course-answers/README.md",
      text:
        "# My Rust Course answers\n\nExported " +
        today() +
        ". " +
        list.length +
        " exercises.\n\n" +
        list.join("\n") +
        "\n",
    });
  return files;
}
async function downloadAnswers() {
  var files = answerFiles();
  if (!files.length) {
    toast("No answers written yet.");
    return;
  }
  if (!FILE_SAVER) {
    toast("Downloads are not available in this view.");
    return;
  }
  try {
    await FILE_SAVER.save({ filename: "rust-course-answers-" + today() + ".zip", data: zip(files) });
    toast("Saved " + (files.length - 1) + " files");
  } catch (e) {
    if (e && e.code === "declined") return;
    toast("Could not save the file here.");
  }
}

/* DLTESTS:BEGIN */
var GRADER_SRC = null;
function graderSrc() {
  if (GRADER_SRC) return Promise.resolve(GRADER_SRC);
  return fetch("py-worker.js")
    .then(function (r) {
      if (!r.ok) throw new Error("status " + r.status);
      return r.text();
    })
    .then(function (t) {
      var m = t.match(/^const GRADER = (".*");\s*$/m);
      if (!m) throw new Error("grader not found");
      GRADER_SRC = JSON.parse(m[1]);
      return GRADER_SRC;
    });
}
function pyTestFile(eid, info, spec, src) {
  var q = function (s) {
    return JSON.stringify(s);
  };
  return (
    '"""Tests for exercise ' +
    eid +
    " (" +
    info.e.t.replace(/"/g, "'") +
    ") from the Python Course.\n\n" +
    "Your answer is in solution.py next to this file. Edit it, then run:\n\n    python -m pytest -q\n\n" +
    'These are the same tests the course page runs, checked by the course\'s own grader\n(embedded at the bottom of this file). Needs pytest (pip install pytest). The course runs Python 3.14;\nmost exercises also work on 3.10 or newer.\n"""\n' +
    "import json\nimport pathlib\n\nimport pytest\n\nHERE = pathlib.Path(__file__).resolve().parent\n" +
    "SPEC = json.loads(" +
    q(JSON.stringify({ main: !!spec.main, cases: spec.cases })) +
    ")\n\n\n" +
    '@pytest.mark.parametrize("case", SPEC["cases"], ids=[c.get("name", str(i)) for i, c in enumerate(SPEC["cases"])])\n' +
    "def test_exercise(case):\n" +
    '    code = (HERE / "solution.py").read_text(encoding="utf-8")\n' +
    '    result = json.loads(_GRADER["grade"](code, {"main": SPEC["main"], "cases": [case]}))[0]\n' +
    '    if not result["ok"]:\n' +
    '        msg = result["msg"]\n' +
    '        if result.get("detail"):\n' +
    '            msg += "\\n" + "\\n".join(result["detail"])\n' +
    '        if result.get("out"):\n' +
    '            msg += "\\n--- your program printed ---\\n" + result["out"]\n' +
    "        pytest.fail(msg, pytrace=False)\n\n\n" +
    "# The course grader, unchanged. It runs your code fresh for every test in a temporary folder.\n" +
    "GRADER_SOURCE = " +
    q(src) +
    "\n" +
    '_GRADER = {"__name__": "course_grader"}\n' +
    'exec(compile(GRADER_SOURCE, "course_grader.py", "exec"), _GRADER)\n'
  );
}
function testBundle(eid, code) {
  var info = exInfo(eid),
    spec = GRADE[eid];
  if (!info || !spec) return Promise.reject(new Error("no tests"));
  var dir = eid.replace(/\./g, "_") + "-" + slug(info.e.t),
    crate = "ex_" + eid.toLowerCase().replace(/[^a-z0-9]+/g, "_");
  var body = code && code.trim() ? code : spec.starter || "";
  var head =
    "// " +
    eid +
    " " +
    info.e.t +
    " (Rust Course)\n// " +
    (spec.mutation
      ? "The code under test is at the top; your tests follow it. cargo test runs them against the real code\n// (the course page also runs them against planted bugs)."
      : "Your code is at the top; the course's hidden tests are in mod grader_tests at the bottom.") +
    "\n// Run: cargo test        Style notes: cargo clippy --all-targets\n\n";
  var toml =
    '[package]\nname = "' +
    crate +
    '"\nversion = "0.1.0"\nedition = "2024"\n\n[dependencies]\n\n[lints.rust]\ndead_code = "allow"\nunused = "allow"\n';
  var readme =
    "# " +
    eid +
    " " +
    info.e.t +
    "\n\nThis folder is a Cargo project with your answer and " +
    (spec.mutation ? "the code your tests check" : "the same tests the course runs") +
    ".\n\n```\ncargo test\n```\n\nEdit `src/lib.rs` until every test passes, then paste your code back into the course page.\nNeeds Rust 1.85 or newer (edition 2024): https://rustup.rs\n";
  return Promise.resolve({
    name: dir + "-cargo.zip",
    files: [
      { name: dir + "/Cargo.toml", text: toml },
      { name: dir + "/README.md", text: readme },
      {
        name: dir + "/src/lib.rs",
        text: (head + rsWithTests(eid, body))
          .replace(/include_str!\("exercise\.rs"\)/g, 'include_str!("lib.rs")')
          .replace(/\s*$/, "\n"),
      },
    ],
  });
}
async function downloadTests(eid) {
  if (!FILE_SAVER) {
    toast("Downloads are not available in this view.");
    return;
  }
  var ta = document.getElementById("ed-" + eid),
    code = ta ? ta.value : editorCode(eid) || "";
  var b;
  try {
    b = await testBundle(eid, code);
  } catch (e) {
    toast("Couldn't build the test files here.");
    return;
  }
  try {
    await FILE_SAVER.save({ filename: b.name, data: zip(b.files) });
    toast("Saved " + b.name + ". Unzip it and run cargo test in the folder.");
  } catch (e) {
    if (e && e.code === "declined") return;
    toast("Could not save the file here.");
  }
}
document.addEventListener("click", function (e) {
  var b = e.target.closest && e.target.closest('[data-act="dltests"]');
  if (!b) return;
  downloadTests(b.dataset.id);
});
function testsDownloadable(spec) {
  return !!(spec && (spec.tests || spec.play));
}
/* DLTESTS:END */
