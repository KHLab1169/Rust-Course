/* Where progress is kept besides this browser: export, import and erase; my-progress.json
   through the local server; starting up in the offline app (which also connects the TA to the
   local server); and the optional cloud sync. Part of the app's shared scope: course.json sets
   the order. */
/* ---------- backup + standalone mode ---------- */
var APP_ID = "rust-course";
function applyBackup(b) {
  if (!b || !b.state || typeof b.state !== "object") throw new Error("bad backup");
  PROGRESS = cleanState(b.state);
  var code = cleanCode(b.code);
  Object.keys(code).forEach(function (k) {
    replaceDraft(k, code[k]);
  });
  showResumeLesson();
  save();
  render();
}
// A file picked with "Import progress": checked, then shown in #importbox until the learner confirms.
var pendingImport = null;
function askImport(text) {
  var b;
  try {
    b = JSON.parse(text);
  } catch (e) {
    b = null;
  }
  if (!b || !b.state || typeof b.state !== "object" || Array.isArray(b.state)) {
    toast("That file is not a progress backup.");
    return;
  }
  // Backups from before the "app" field was added have none: accept those.
  if (b.app != null && b.app !== APP_ID) {
    toast("That backup is from another course (" + String(b.app).slice(0, 40) + "), so it wasn't loaded.");
    return;
  }
  var incoming = cleanState(b.state);
  pendingImport = { app: APP_ID, state: incoming, code: cleanCode(b.code) };
  var box = document.getElementById("importbox");
  if (!box) return;
  var plural = function (n, word) {
    return n + " " + word + (n === 1 ? "" : "s");
  };
  var count = function (st) {
    return (
      plural(Object.keys(st.done || {}).length, "lesson") +
      " and " +
      plural(Object.keys(st.ex || {}).length, "exercise")
    );
  };
  var when =
    typeof b.exported === "string" && STATE_DATE.test(b.exported.slice(0, 10)) ? b.exported.slice(0, 10) : "";
  box.querySelector(".imp-what").textContent =
    "The file" +
    (when ? " from " + when : "") +
    " has " +
    count(incoming) +
    " done. " +
    "Loading it replaces your progress here (" +
    count(PROGRESS) +
    " done).";
  box.hidden = false;
}
// Erase this course's progress everywhere it is kept, then reload so every view starts clean.
// Kept: the study schedule (days, time, minutes) and display settings (stored separately).
async function resetProgress() {
  var fresh = defaults();
  ["days", "time", "minutes"].forEach(function (k) {
    if (PROGRESS[k] != null) fresh[k] = PROGRESS[k];
  });
  // Code drafts saved to the account before this moment are ignored from now on (see codeLoadRemote).
  fresh.codeResetAt = Date.now();
  PROGRESS = fresh;
  CODE = {};
  REVIEW = {};
  try {
    localStorage.setItem(KEY, JSON.stringify(PROGRESS));
    localStorage.removeItem(CODEKEY);
    localStorage.removeItem("rscc.review");
  } catch (e) {}
  toast("Erasing your progress...");
  // Wait for the saved copies to be overwritten before reloading, or the old progress would come back.
  try {
    if (typeof DISK !== "undefined" && DISK)
      await fetch("api/progress", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: diskBody(),
      });
    if (CLOUD.doc) await pushToCloud();
  } catch (e) {}
  location.reload();
}
var browserDL = {
  save: async function (o) {
    var a = document.createElement("a");
    a.href = URL.createObjectURL(new Blob([o.data], { type: "application/octet-stream" }));
    a.download = o.filename;
    document.body.appendChild(a);
    a.click();
    setTimeout(function () {
      URL.revokeObjectURL(a.href);
      a.remove();
    }, 1000);
  },
};
/* DISK:BEGIN */
var DISK = false,
  diskTimer = 0;
async function diskInit() {
  if (!/^(127\.0\.0\.1|localhost)$/.test(location.hostname)) return false;
  var j;
  try {
    var r = await fetch("api/progress", { cache: "no-store" });
    if (!r.ok) return false;
    j = await r.json();
  } catch (e) {
    return false;
  }
  DISK = true;
  diskStatus(true);
  var d = j && j.data,
    dts = (d && d.state && d.state.ts) || 0;
  if (dts > (PROGRESS.ts || 0)) {
    applyBackup(d);
    toast("Loaded your progress from this computer");
  } else if (PROGRESS.ts) diskPush();
  return dts > 0 || !!PROGRESS.ts;
}
function diskBody() {
  return JSON.stringify({
    app: "rust-course",
    version: 1,
    exported: new Date().toISOString(),
    state: PROGRESS,
    code: CODE,
  });
}
// The header says whether the last save reached my-progress.json. When it didn't (the course was
// stopped, the disk is full, the folder is read-only), the progress is still in this browser.
function diskStatus(ok) {
  var el = document.getElementById("sync");
  if (el) el.setAttribute("data-s", ok ? "local" : "error");
  var t = document.getElementById("sync-t");
  if (t)
    t.textContent = ok ? "Saved on this computer" : "Couldn't save to this computer, kept in this browser";
}
function diskPush(leaving) {
  clearTimeout(diskTimer);
  var b = diskBody();
  try {
    fetch("api/progress", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: b,
      keepalive: !!leaving && b.length < 60000,
    }).then(
      function (r) {
        diskStatus(r.ok);
      },
      function () {
        if (!leaving) diskStatus(false);
      },
    );
  } catch (e) {
    diskStatus(false);
  }
}
function diskSoon() {
  clearTimeout(diskTimer);
  diskTimer = setTimeout(diskPush, 800);
}
window.addEventListener("pagehide", function () {
  if (DISK) diskPush(true);
});
/* DISK:END */
/* TALOCAL:BEGIN */
var TA_LOCAL = "";
function taMsgs(input) {
  return typeof input === "string" ? [{ role: "user", content: input }] : input;
}
async function taLocalCall(input, json, signal) {
  var r = await fetch("api/ta", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ messages: taMsgs(input), json: !!json }),
    signal: signal,
  });
  var j = {};
  try {
    j = await r.json();
  } catch (e) {}
  if (!r.ok) throw { code: "local", message: j.error || "HTTP " + r.status };
  return j.text || "";
}
async function taLocalInit() {
  if (SAMPLE || !/^(127\.0\.0\.1|localhost)$/.test(location.hostname)) return;
  var st;
  try {
    var r = await fetch("api/ta", { cache: "no-store" });
    if (!r.ok) return;
    st = await r.json();
  } catch (e) {
    return;
  }
  if (!st || !st.ok) return;
  TA_LOCAL = st.model || "a local model";
  var f = async function (input, opts) {
    opts = opts || {};
    var text;
    try {
      text = await taLocalCall(input, false, opts.signal);
    } catch (e) {
      if (e && e.name === "AbortError") throw { code: "cancelled" };
      throw e;
    }
    if (opts.onText)
      try {
        opts.onText({ text: text, delta: text });
      } catch (e) {}
    return { text: text, truncated: false };
  };
  f.json = async function (input, opts) {
    var text = await taLocalCall(input, true, opts && opts.signal);
    var m = /\{[\s\S]*\}|\[[\s\S]*\]/.exec(text);
    try {
      return JSON.parse(m ? m[0] : text);
    } catch (e) {
      throw { code: "invalid_json" };
    }
  };
  SAMPLE = f;
  PROGRESS.taOff = 0;
  if (typeof render === "function")
    try {
      render();
    } catch (e) {}
}
/* TALOCAL:END */
async function initStandalone() {
  FILE_SAVER = browserDL;
  setSync("local");
  taLocalInit();
  if (await diskInit()) return;
  if (PROGRESS.ts) return;
  try {
    var r = await fetch("progress.json", { cache: "no-store" });
    if (r.ok) {
      applyBackup(await r.json());
      toast("Loaded your saved progress");
    }
  } catch (e) {}
}

/* ---------- cloud sync (optional) ---------- */
function withTimeout(p, ms) {
  return Promise.race([
    p,
    new Promise(function (_, rej) {
      setTimeout(function () {
        rej(new Error("timeout"));
      }, ms);
    }),
  ]);
}
async function initCloud() {
  if (!window.claude || !window.claude.use) return initStandalone();
  try {
    var caps = await Promise.all([
      window.claude.use("db"),
      window.claude.use("user"),
      window.claude.use("downloads"),
      window.claude.use("sample"),
    ]);
    FILE_SAVER = caps[2];
    SAMPLE = caps[3] || null;
    var id = caps[1] ? await caps[1].id() : null;
    if (!caps[0] || !id) {
      render();
      setSync("local");
      return;
    }
    CLOUD.db = caps[0];
    CLOUD.userId = id;
    CLOUD.doc = caps[0].doc("data/users/" + id + "/rust1");
    var snap = await withTimeout(CLOUD.doc.get(), 10000);
    if (snap.exists) {
      var d = snap.data();
      if ((d.ts || 0) > PROGRESS.ts) {
        PROGRESS = cleanState(JSON.parse(JSON.stringify(d)));
        try {
          localStorage.setItem(KEY, JSON.stringify(PROGRESS));
        } catch (e) {}
        setSync("cloud");
      } else if (PROGRESS.ts > (d.ts || 0)) {
        await pushToCloud();
      } else setSync("cloud");
    } else if (PROGRESS.ts > 0) {
      await pushToCloud();
    } else setSync("cloud");
    if (!PROGRESS.migA) {
      try {
        var o1 = await withTimeout(caps[0].doc("data/users/" + id + "/rust0").get(), 10000);
        migrateV1(o1.exists ? o1.data() : {});
        save();
      } catch (e) {}
    }
    render();
  } catch (e) {
    setSync("error");
    render();
  }
}
