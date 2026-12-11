/* The Python runner: Pyodide in a web worker, or in the page when a worker can't start. pyCall()
   sends it code and waits for the answer; pyReset() starts it again. Part of the app's shared
   scope: course.json sets the order. */
/* ================= Python runner (Pyodide in a worker) ================= */
var PY = { w: null, ready: null, seq: 0, pending: {}, failed: false, status: "" };
/* RUNTIME:BEGIN */
function pyInPage() {
  var base = new URL("pyodide/", document.baseURI).href;
  return Promise.all([import(base + "pyodide.mjs"), graderSrc()]).then(function (r) {
    return r[0]
      .loadPyodide({ indexURL: base, stdLibURL: base + "python_stdlib.zip.wasm" })
      .then(function (py) {
        return fetch(base + "tzdata.whl.wasm")
          .then(function (z) {
            return z.ok ? z.arrayBuffer() : null;
          })
          .then(
            function (buf) {
              if (buf)
                py.unpackArchive(buf, "zip", {
                  extractDir: py.runPython("import site; site.getsitepackages()[0]"),
                });
            },
            function () {},
          )
          .then(function () {
            py.runPython(r[1]);
            var fw = {
              inPage: true,
              onmessage: null,
              terminate: function () {},
              postMessage: function (m) {
                setTimeout(function () {
                  var out;
                  try {
                    var fn = py.globals.get(m.type);
                    out = {
                      id: m.id,
                      result:
                        m.type === "run"
                          ? fn(m.code, m.stdin || "")
                          : m.type === "grade"
                            ? fn(m.code, m.spec)
                            : fn(m.code),
                    };
                  } catch (e) {
                    out = { id: m.id, error: String((e && e.message) || e) };
                  }
                  if (fw.onmessage) fw.onmessage({ data: out });
                }, 0);
              },
            };
            return fw;
          });
      });
  });
}
function pyStart() {
  if (PY.ready) return PY.ready;
  if (PY.pageFw) {
    PY.w = PY.pageFw;
    PY.ready = Promise.resolve(PY.pageFw);
    return PY.ready;
  } // keep the in-page runtime once loaded
  PY.ready = new Promise(function (res, rej) {
    var settled = false;
    function viaPage(why) {
      if (settled) return;
      settled = true;
      try {
        PY.w && PY.w.terminate();
      } catch (e) {}
      PY.status = "in-page";
      if (typeof console !== "undefined")
        console.warn("Python worker unavailable (" + why + "); running Python in the page instead.");
      pyInPage().then(
        function (fw) {
          PY.w = fw;
          PY.pageFw = fw;
          fw.onmessage = function (ev) {
            var m = ev.data || {},
              p = PY.pending[m.id];
            if (p) {
              delete PY.pending[m.id];
              clearTimeout(p.t);
              p.res(m);
            }
          };
          toast(
            "Python is running inside the page because this browser blocked the background runner. It works, but long programs make the page wait.",
          );
          res(fw);
        },
        function (e) {
          PY.failed = true;
          rej(e);
        },
      );
    }
    var w;
    try {
      w = new Worker("py-worker.js", { type: "module" });
    } catch (e) {
      viaPage(String((e && e.message) || e));
      return;
    }
    PY.w = w;
    var guard = setTimeout(function () {
      PY.failed = true;
      rej(new Error("Python took too long to load"));
    }, 120000);
    w.onmessage = function (ev) {
      var m = ev.data || {};
      if (m.type === "ready") {
        clearTimeout(guard);
        if (!settled) {
          settled = true;
          PY.status = "worker";
          res(w);
        }
        return;
      }
      if (m.type === "fail") {
        clearTimeout(guard);
        viaPage(m.error || "failed");
        return;
      }
      var p = PY.pending[m.id];
      if (p) {
        delete PY.pending[m.id];
        clearTimeout(p.t);
        p.res(m);
      }
    };
    w.onerror = function (e) {
      clearTimeout(guard);
      if (!settled) viaPage((e && e.message) || "worker error");
    };
    /* RUNTIME:END */
  });
  return PY.ready;
}
function pyReset() {
  try {
    PY.w && PY.w.terminate();
  } catch (e) {}
  PY.w = null;
  PY.ready = null;
  PY.failed = false;
}
function pyCall(msg, ms) {
  return pyStart().then(function (w) {
    return new Promise(function (res) {
      var id = ++PY.seq;
      var t = setTimeout(function () {
        delete PY.pending[id];
        pyReset();
        res({ id: id, timeout: true });
      }, ms);
      PY.pending[id] = { res: res, t: t };
      w.postMessage(Object.assign({ id: id }, msg));
    });
  });
}
