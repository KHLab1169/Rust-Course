/* ANIM player: step-by-step animated explainers inside a lesson's "The idea" section.
   ANIM.def(id, spec) registers one; deepIntro adds <div class="anim" data-anim="ID">, and the
   player mounts it when it appears. spec = {title, dur, caps:[[t,html]], chaps:[[t,label]],
   build(stage, H) -> render(t), tryit?: {label, value, run(text) -> html},
   checks?: [{t, q, opts, a, why}]}: playing pauses at t and asks the question first.
   The stage is 800 x 720 units and scales to the column, so text stays large on a phone. */
var ANIM = (function () {
  var defs = {},
    pos = {},
    done = {};
  function clamp(x) {
    return x < 0 ? 0 : x > 1 ? 1 : x;
  }
  function ease(x) {
    x = clamp(x);
    return x < 0.5 ? 2 * x * x : 1 - Math.pow(-2 * x + 2, 2) / 2;
  }
  var H = {
    W: 800,
    H: 720,
    clamp: clamp,
    ease: ease,
    prog: function (t, a, b) {
      return ease((t - a) / (b - a));
    },
    vis: function (t, a, b) {
      return Math.min(H.prog(t, a, a + 0.45), 1 - H.prog(t, b - 0.45, b));
    },
    lerp: function (a, b, p) {
      return a + (b - a) * p;
    },
    el: function (stage, cls, html, parent) {
      var d = document.createElement("div");
      d.className = "an-a " + cls;
      if (html != null) d.innerHTML = html;
      (parent || stage).appendChild(d);
      return d;
    },
    put: function (e, x, y, o, s) {
      e.style.transform = "translate(" + x + "px," + y + "px)" + (s && s !== 1 ? " scale(" + s + ")" : "");
      e.style.opacity = o;
      e.style.visibility = o > 0.001 ? "visible" : "hidden";
    },
    /* an arrow from (x1,y1) to (x2,y2); the element needs class an-line */
    line: function (e, x1, y1, x2, y2, o) {
      var dx = x2 - x1,
        dy = y2 - y1,
        len = Math.sqrt(dx * dx + dy * dy);
      e.style.width = len + "px";
      e.style.transform = "translate(" + x1 + "px," + y1 + "px) rotate(" + Math.atan2(dy, dx) + "rad)";
      e.style.opacity = o;
      e.style.visibility = o > 0.001 ? "visible" : "hidden";
    },
    capAt: function (caps, t) {
      var c = caps[0][1];
      for (var k = 0; k < caps.length; k++) if (t >= caps[k][0]) c = caps[k][1];
      return c;
    },
    esc: function (s) {
      return String(s).replace(/[&<>"]/g, function (c) {
        return { "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" }[c];
      });
    },
  };
  function fmt(s) {
    s = Math.floor(s);
    return Math.floor(s / 60) + ":" + String(s % 60).padStart(2, "0");
  }

  function mount(host) {
    var id = host.dataset.anim,
      spec = defs[id];
    if (!spec || host.dataset.on) return;
    host.dataset.on = "1";
    var tid = "an-" + id.replace(/\W/g, "_");
    host.innerHTML =
      '<div class="an-head"><span class="an-tag">Watch it</span><b>' +
      H.esc(spec.title) +
      "</b></div>" +
      '<div class="an-box"><div class="an-stage" aria-hidden="true"></div><button type="button" class="an-big" aria-label="Play the animation"><span></span></button></div>' +
      '<div class="an-quiz" hidden></div>' +
      '<p class="an-cap" aria-live="polite"></p>' +
      '<div class="an-ctl"><button type="button" class="an-play">Play</button>' +
      '<button type="button" class="an-prev" aria-label="Previous step">&#9664; Step</button>' +
      '<button type="button" class="an-next" aria-label="Next step">Step &#9654;</button>' +
      '<input type="range" class="an-scrub" min="0" max="' +
      spec.dur +
      '" step="0.05" value="0" aria-label="Position in the animation">' +
      '<span class="an-time"></span>' +
      '<select class="an-speed" aria-label="Speed"><option value="0.75">0.75&times;</option><option value="1" selected>1&times;</option><option value="1.5">1.5&times;</option></select></div>' +
      '<div class="an-chap"></div>' +
      (spec.tryit
        ? '<div class="an-try"><label for="' +
          tid +
          '">' +
          spec.tryit.label +
          '</label><input id="' +
          tid +
          '" spellcheck="false" autocomplete="off" value="' +
          H.esc(spec.tryit.value) +
          '"><div class="an-tryout" aria-live="polite"></div></div>'
        : "");
    var q = function (s) {
      return host.querySelector(s);
    };
    var box = q(".an-box"),
      stage = q(".an-stage"),
      cap = q(".an-cap"),
      play = q(".an-play"),
      big = q(".an-big"),
      scrub = q(".an-scrub"),
      time = q(".an-time"),
      speed = q(".an-speed"),
      chap = q(".an-chap");
    var hs = {};
    for (var k in H) hs[k] = H[k];
    hs.el = function (cls, html, parent) {
      return H.el(stage, cls, html, parent);
    };
    var render = spec.build(stage, hs);
    var steps = spec.caps.map(function (c) {
      return c[0];
    });
    var T = pos[id] || 0,
      playing = false,
      last = 0;
    var quiz = q(".an-quiz"),
      checks = spec.checks || [],
      skipQ = false;
    function closeQuiz() {
      quiz.hidden = true;
      quiz.innerHTML = "";
    }
    function openQuiz(k) {
      var c = checks[k],
        order = c.opts
          .map(function (_, i) {
            return i;
          })
          .sort(function () {
            return Math.random() - 0.5;
          });
      quiz.hidden = false;
      quiz.innerHTML =
        '<p class="an-qq"><b>Predict:</b> ' +
        c.q +
        '</p><div class="an-opts">' +
        order
          .map(function (i) {
            return '<button type="button" data-i="' + i + '">' + c.opts[i] + "</button>";
          })
          .join("") +
        '</div><p class="an-qf" aria-live="polite"></p><div class="an-qrow"><button type="button" class="an-skipq">Skip the questions</button></div>';
      quiz.querySelectorAll(".an-opts button").forEach(function (b) {
        b.addEventListener("click", function () {
          var i = Number(b.dataset.i),
            ok = i === c.a;
          done[id + "|" + k] = true;
          quiz.querySelectorAll(".an-opts button").forEach(function (x) {
            x.disabled = true;
            if (Number(x.dataset.i) === c.a) x.classList.add("right");
          });
          if (!ok) b.classList.add("wrong");
          quiz.querySelector(".an-qf").innerHTML =
            (ok ? '<span class="an-ok">Right.</span> ' : '<span class="an-no">Not quite.</span> ') + c.why;
          var row = quiz.querySelector(".an-qrow");
          row.innerHTML = '<button type="button" class="an-cont">Continue &#9654;</button>';
          row.querySelector("button").addEventListener("click", function () {
            closeQuiz();
            setPlay(true);
          });
          row.querySelector("button").focus();
        });
      });
      quiz.querySelector(".an-skipq").addEventListener("click", function () {
        skipQ = true;
        closeQuiz();
        setPlay(true);
      });
      var first = quiz.querySelector(".an-opts button");
      if (first) first.focus({ preventScroll: true });
    }
    function fit() {
      var w = box.clientWidth;
      if (w) stage.style.transform = "scale(" + w / H.W + ")";
    }
    try {
      new ResizeObserver(fit).observe(box);
    } catch (e) {
      window.addEventListener("resize", fit);
    }
    fit();
    spec.chaps.forEach(function (c) {
      var b = document.createElement("button");
      b.type = "button";
      b.textContent = c[1];
      b.addEventListener("click", function () {
        setPlay(false);
        seek(c[0] + 0.01);
      });
      chap.appendChild(b);
    });
    function show() {
      render(T);
      var c = H.capAt(spec.caps, T);
      if (cap.innerHTML !== c) cap.innerHTML = c;
      scrub.value = T;
      time.textContent = fmt(T) + " / " + fmt(spec.dur);
      pos[id] = T;
      var cur = 0;
      spec.chaps.forEach(function (c, k) {
        if (T >= c[0]) cur = k;
      });
      [].forEach.call(chap.children, function (b, k) {
        b.setAttribute("aria-current", k === cur ? "true" : "false");
      });
      big.hidden = playing || (T > 0 && T < spec.dur);
    }
    function seek(t) {
      closeQuiz();
      T = Math.max(0, Math.min(spec.dur, t));
      show();
    }
    function setPlay(v) {
      playing = v;
      if (v) {
        closeQuiz();
        if (T >= spec.dur) {
          T = 0;
        }
        last = performance.now();
        requestAnimationFrame(tick);
      }
      play.textContent = v ? "Pause" : T >= spec.dur ? "Replay" : "Play";
      show();
    }
    function tick(now) {
      if (!playing) return;
      if (!host.isConnected) {
        playing = false;
        return;
      }
      var nT = T + Math.min(0.1, (now - last) / 1000) * Number(speed.value);
      last = now;
      if (!skipQ)
        for (var ck = 0; ck < checks.length; ck++) {
          if (!done[id + "|" + ck] && checks[ck].t > T && checks[ck].t <= nT) {
            T = checks[ck].t;
            setPlay(false);
            openQuiz(ck);
            return;
          }
        }
      T = nT;
      if (T >= spec.dur) {
        T = spec.dur;
        setPlay(false);
        return;
      }
      show();
      requestAnimationFrame(tick);
    }
    play.addEventListener("click", function () {
      setPlay(!playing);
    });
    big.addEventListener("click", function () {
      setPlay(true);
    });
    stage.addEventListener("click", function () {
      setPlay(!playing);
    });
    scrub.addEventListener("input", function () {
      setPlay(false);
      seek(Number(scrub.value));
    });
    q(".an-next").addEventListener("click", function () {
      setPlay(false);
      var n = steps.filter(function (s) {
        return s > T + 0.05;
      })[0];
      seek(n == null ? spec.dur : Math.min(spec.dur, n + 0.9));
    });
    q(".an-prev").addEventListener("click", function () {
      setPlay(false);
      var p = steps
        .filter(function (s) {
          return s < T - 1.2;
        })
        .pop();
      seek(p == null ? 0 : p + 0.9);
    });
    if (spec.tryit) {
      var inp = q(".an-try input"),
        out = q(".an-tryout");
      var run = function () {
        try {
          out.innerHTML = spec.tryit.run(inp.value);
        } catch (e) {
          out.innerHTML = '<p class="an-err">That didn\'t work: ' + H.esc(e.message) + "</p>";
        }
      };
      inp.addEventListener("input", run);
      run();
    }
    host.anSeek = function (t) {
      setPlay(false);
      seek(t);
    }; /* used by the page tests */
    seek(T);
    setPlay(false);
  }
  function scan(root) {
    (root || document).querySelectorAll(".anim[data-anim]:not([data-on])").forEach(function (h) {
      var d = h.closest("details");
      if (!d || d.open) mount(h);
    });
  }
  document.addEventListener(
    "toggle",
    function (e) {
      if (e.target.open) scan(e.target);
    },
    true,
  );
  if (typeof MutationObserver !== "undefined") {
    new MutationObserver(function () {
      scan();
    }).observe(document.documentElement, { childList: true, subtree: true });
  }
  document.addEventListener("DOMContentLoaded", function () {
    scan();
  });
  return {
    def: function (id, spec) {
      defs[id] = spec;
    },
    has: function (id) {
      return !!defs[id];
    },
    /* collapsed until the learner opens it; the player mounts on first open */
    html: function (id) {
      if (!defs[id]) return "";
      var m = Math.max(1, Math.round(defs[id].dur / 60));
      return (
        '<details class="an-wrap"><summary><span class="an-tag">Watch it</span> <b>' +
        H.esc(defs[id].title) +
        '</b> <span class="an-len">animation, about ' +
        m +
        ' min</span></summary><div class="anim" data-anim="' +
        id +
        '"></div></details>'
      );
    },
    scan: scan,
    H: H,
    get: function (id) {
      return defs[id];
    },
  };
})();
