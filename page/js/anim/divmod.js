/* Full groups and leftovers: integer division and remainder, then the seconds ladder.
   cfg = {op: "//" or "/", lang: "Python" or "Rust", code: [4 html lines]} */
function ANIM_DIVMOD(cfg) {
  var op = cfg.op;
  function C(s) {
    return "<code>" + s + "</code>";
  }
  return {
    title: "Full groups and leftovers: " + op + " and %",
    dur: 50,
    checks: [
      {
        t: 9.3,
        q: "14 marbles in bags of 4. How many <b>full</b> bags?",
        opts: ["3", "4", "2"],
        a: 0,
        why: "3 bags hold 12 marbles. A fourth bag would need 16.",
      },
      {
        t: 33.7,
        q: "Hours are done. What moves down to the minutes step?",
        opts: ["The leftover, 61", "All 3661 seconds", "The 1 hour"],
        a: 0,
        why: "Only what is left after the full hours still needs splitting.",
      },
    ],
    chaps: [
      [0, "Marbles"],
      [16, "61 seconds"],
      [28, "3661 seconds"],
      [41, "The code"],
    ],
    caps: [
      [0, "14 marbles, and each bag holds 4. How many full bags, and how many are left?"],
      [3.6, "Fill the bags one at a time…"],
      [9.4, C(op) + " counts the full groups: " + C("14 " + op + " 4") + " is 3"],
      [11.2, C("%") + " keeps what is left over: " + C("14 % 4") + " is 2"],
      [13, "Check it: 3 bags × 4 marbles + 2 left = 14"],
      [16, "Seconds work the same way. A minute is a bag of 60 seconds."],
      [21.6, C("61 " + op + " 60") + " is 1 full minute"],
      [23.6, C("61 % 60") + " is 1 second left over, so 61 seconds is 1 min 1 s"],
      [28, "3661 seconds. First, hours: bags of 3600 seconds."],
      [33.8, "Only the leftover, 61, moves down a step"],
      [35.8, "Then ask the same two questions about minutes"],
      [39, "3661 seconds is 1 h 1 min 1 s"],
      [41, "In " + cfg.lang + ", that is four lines: the same two questions, twice"],
      [47, C(op) + " for full groups, " + C("%") + " for the leftover, then repeat on the leftover"],
    ],
    build: function (stage, H) {
      var el = H.el,
        put = H.put,
        prog = H.prog,
        vis = H.vis,
        lerp = H.lerp,
        i;
      function sc() {
        var d = document.createElement("div");
        d.style.cssText = "position:absolute;inset:0";
        stage.appendChild(d);
        return d;
      }
      function glow(e, g, soft) {
        e.style.boxShadow = g > 0 ? "0 0 0 " + 9 * g + "px var(" + soft + ")" : "none";
      }
      /* scene 1 */
      var s1 = sc();
      var h1 = el("an-hd", "14 marbles, bags of 4<small>How many full bags? How many left over?</small>", s1);
      var BX = [
          [110, 320],
          [420, 320],
          [110, 420],
        ],
        LX = [420, 420];
      var bags = BX.map(function () {
        var b = el("an-bag", null, s1);
        b.style.width = "224px";
        b.style.height = "72px";
        return b;
      });
      var lbag = el("an-bag left", null, s1);
      lbag.style.width = "120px";
      lbag.style.height = "72px";
      var d1 = [];
      for (i = 0; i < 14; i++) d1.push(el("an-dot", null, s1));
      var e1 = el("an-eq", C("14 " + op + " 4") + ' = <b style="color:var(--blue)">3</b> full bags', s1);
      var e2 = el("an-eq", C("14 % 4") + ' = <b style="color:var(--an-lo)">2</b> left over', s1);
      var e3 = el("an-eq", "Check: 3 × 4 + 2 = 14", s1);
      /* scene 2 */
      var s2 = sc();
      var h2 = el(
        "an-hd",
        "61 seconds, bags of 60<small>A minute is a bag that holds 60 seconds</small>",
        s2,
      );
      var mb = el("an-bag", null, s2);
      mb.style.width = "322px";
      mb.style.height = "202px";
      var ml = el("an-lbl", "1 minute = 60 seconds", s2);
      var lb2 = el("an-bag left", null, s2);
      lb2.style.width = "66px";
      lb2.style.height = "66px";
      var d2 = [];
      for (i = 0; i < 61; i++) d2.push(el("an-dot s", null, s2));
      var e4 = el("an-eq", C("61 " + op + " 60") + ' = <b style="color:var(--blue)">1</b> full minute', s2);
      var e5 = el("an-eq", C("61 % 60") + ' = <b style="color:var(--an-lo)">1</b> second left', s2);
      var r2 = el(
        "an-big-t",
        '<span style="color:var(--blue)">1 min</span> <span style="color:var(--an-lo)">1 s</span>',
        s2,
      );
      /* scene 3 */
      var s3 = sc();
      var c1 = el("an-chip", "3661", s3);
      var q1 = el(
        "an-q",
        "<i>full hours?</i>" + C("3661 " + op + " 3600") + ' = <b style="color:var(--blue)">1 h</b>',
        s3,
      );
      var q2 = el(
        "an-q",
        "<i>left over?</i>" + C("3661 % 3600") + ' = <b style="color:var(--an-lo)">61</b>',
        s3,
      );
      var mv = el("an-chip lo", "61", s3);
      var ar = el("an-big-t", '<span style="color:var(--an-lo)">↳</span>', s3);
      var q3 = el(
        "an-q",
        "<i>full minutes?</i>" + C("61 " + op + " 60") + ' = <b style="color:var(--blue)">1 min</b>',
        s3,
      );
      var q4 = el(
        "an-q",
        "<i>left over?</i>" + C("61 % 60") + ' = <b style="color:var(--an-lo)">1 s</b>',
        s3,
      );
      var r3 = el(
        "an-big-t",
        '3661 s = <span style="color:var(--blue)">1 h 1 min</span> <span style="color:var(--an-lo)">1 s</span>',
        s3,
      );
      var code = el(
        "an-code",
        cfg.code
          .map(function (l) {
            return "<div>" + l + "</div>";
          })
          .join(""),
        s3,
      );
      var qs = [q1, q2, q3, q4];
      return function (t) {
        var o1 = vis(t, 0, 16),
          o2 = vis(t, 16, 28),
          o3 = vis(t, 28, 99);
        [
          [s1, o1],
          [s2, o2],
          [s3, o3],
        ].forEach(function (p) {
          p[0].style.opacity = p[1];
          p[0].style.visibility = p[1] > 0 ? "visible" : "hidden";
        });
        if (o1 > 0) {
          put(h1, 40, 30, prog(t, 0.1, 0.6));
          var ob = prog(t, 3, 3.6);
          bags.forEach(function (b, k) {
            put(b, BX[k][0], BX[k][1], ob);
            glow(b, prog(t, 9.4, 9.9) * (1 - prog(t, 11, 11.4)), "--blue-soft");
          });
          put(lbag, LX[0], LX[1], ob);
          glow(lbag, prog(t, 11.2, 11.7) * (1 - prog(t, 12.9, 13.3)), "--an-lo-soft");
          for (i = 0; i < 14; i++) {
            var a = 4 + 0.36 * i,
              p = prog(t, a, a + 0.55),
              sx = 155 + (i % 7) * 72,
              sy = i < 7 ? 160 : 222;
            var b = Math.floor(i / 4),
              k = i % 4;
            var tx = i < 12 ? BX[b][0] + 12 + k * 52 : LX[0] + 14 + (i - 12) * 52,
              ty = (i < 12 ? BX[b][1] : LX[1]) + 16;
            var lift = -40 * Math.sin(Math.PI * H.clamp((t - a) / 0.55));
            put(d1[i], lerp(sx, tx, p), lerp(sy, ty, p) + lift, prog(t, 0.8 + 0.06 * i, 1.2 + 0.06 * i));
            d1[i].style.background = i >= 12 && p > 0.85 ? "var(--an-lo)" : "var(--blue)";
          }
          put(e1, 40, 540, prog(t, 9.4, 9.9));
          put(e2, 40, 592, prog(t, 11.2, 11.7));
          put(e3, 40, 650, prog(t, 13, 13.5));
        }
        if (o2 > 0) {
          put(h2, 40, 30, 1);
          put(mb, 150, 280, prog(t, 16.6, 17.1));
          put(ml, 150, 492, prog(t, 16.8, 17.3));
          put(lb2, 540, 348, prog(t, 16.6, 17.1));
          for (i = 0; i < 61; i++) {
            var a2 = 17.3 + 0.06 * i,
              p2 = prog(t, a2, a2 + 0.45);
            var sx2 = 176 + (i % 16) * 28,
              sy2 = 140 + Math.floor(i / 16) * 28;
            var tx2 = i < 60 ? 164 + (i % 10) * 30 : 562,
              ty2 = i < 60 ? 294 + Math.floor(i / 10) * 30 : 370;
            put(d2[i], lerp(sx2, tx2, p2), lerp(sy2, ty2, p2), prog(t, 16.4, 16.9));
            d2[i].style.background = i === 60 && p2 > 0.85 ? "var(--an-lo)" : "var(--blue)";
          }
          glow(mb, prog(t, 21.6, 22) * (1 - prog(t, 23.3, 23.7)), "--blue-soft");
          glow(lb2, prog(t, 23.6, 24) * (1 - prog(t, 25.6, 26)), "--an-lo-soft");
          put(e4, 40, 560, prog(t, 21.6, 22.1));
          put(e5, 40, 614, prog(t, 23.6, 24.1));
          put(r2, 520, 440, prog(t, 25, 25.5));
        }
        if (o3 > 0) {
          var dim = 1 - 0.5 * prog(t, 40.6, 41.2);
          put(c1, 40, 96, prog(t, 28.3, 28.8) * dim);
          put(q1, 220, 92, prog(t, 30.4, 30.9));
          put(q2, 220, 142, prog(t, 32, 32.5));
          var pm = prog(t, 33.8, 35.2);
          put(mv, lerp(640, 70, pm), lerp(142, 266, pm), prog(t, 32.7, 33.1) * (pm < 1 ? 1 : dim));
          put(ar, 16, 258, prog(t, 35, 35.4) * dim);
          put(q3, 220, 262, prog(t, 36.2, 36.7));
          put(q4, 220, 312, prog(t, 37.6, 38.1));
          put(r3, Math.round((800 - r3.offsetWidth) / 2), 380, prog(t, 39, 39.5) * dim);
          put(code, 40, 468, prog(t, 41, 41.5));
          for (var n = 0; n < 4; n++) {
            var on = t >= 41.7 + 1.3 * n && t < 41.7 + 1.3 * (n + 1);
            code.children[n].classList.toggle("an-on", on);
            qs[n].classList.toggle("an-on", on);
            if (!on && t > 41) qs[n].style.opacity = Math.min(+qs[n].style.opacity, 0.6);
          }
        }
      };
    },
    tryit: {
      label: "Try it with your own number of seconds",
      value: "3661",
      run: function (v) {
        v = v.trim();
        if (!/^\d{1,9}$/.test(v)) return '<p class="an-err">Type a whole number of seconds, like 3661.</p>';
        var n = Number(v),
          h = Math.floor(n / 3600),
          l = n % 3600,
          m = Math.floor(l / 60),
          s = l % 60;
        return (
          '<ol class="an-rows"><li><span>full hours? ' +
          n +
          " " +
          op +
          ' 3600 = <b class="an-b">' +
          h +
          "</b></span><span>left over? " +
          n +
          ' % 3600 = <b class="an-l">' +
          l +
          "</b></span></li>" +
          "<li><span>full minutes? " +
          l +
          " " +
          op +
          ' 60 = <b class="an-b">' +
          m +
          "</b></span><span>left over? " +
          l +
          ' % 60 = <b class="an-l">' +
          s +
          "</b></span></li></ol>" +
          '<p class="an-res">' +
          n +
          " seconds is " +
          h +
          " h " +
          m +
          " min " +
          s +
          " s</p>"
        );
      },
    },
  };
}
