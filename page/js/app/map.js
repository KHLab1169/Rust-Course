/* The map, the course's overview page: a track's lessons drawn as a path, this week's activity,
   a heat map of study days, and progress by module. Part of the app's shared scope: course.json
   sets the order. */
/* MAP:BEGIN */
var PZ_ICON = {
  book: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linejoin="round"><path d="M3 5c3-1 6-1 9 1 3-2 6-2 9-1v14c-3-1-6-1-9 1-3-2-6-2-9-1z"/><path d="M12 6v14"/></svg>',
  pen: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M4 20l4-1 11-11-3-3L5 16z"/><path d="M14 6l3 3"/></svg>',
  layers:
    '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linejoin="round"><path d="M12 3l9 5-9 5-9-5z"/><path d="M3 13l9 5 9-5"/></svg>',
  redo: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M20 12a8 8 0 1 1-2.3-5.7"/><path d="M20 4v5h-5"/></svg>',
  route:
    '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="6" cy="19" r="2"/><circle cx="18" cy="5" r="2"/><path d="M8 19h7a3.5 3.5 0 0 0 0-7H9a3.5 3.5 0 0 1 0-7h7"/></svg>',
  check:
    '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="3" stroke-linecap="round" stroke-linejoin="round"><path d="M5 12l5 5 9-10"/></svg>',
  half: '<svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="8" fill="none" stroke="currentColor" stroke-width="2.5"/><path d="M12 4a8 8 0 0 1 0 16z" fill="currentColor"/></svg>',
  ring: '<svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="8" fill="none" stroke="currentColor" stroke-width="2.5"/></svg>',
};
var PZ_RINGS = ["#6366F1", "#0EA5E9", "#F59E0B", "#EC4899", "#10B981", "#8B5CF6"];
function pzStats(mods) {
  var r = { all: [], done: 0, exT: 0, exD: 0, modsDone: 0, due: 0 },
    t = today();
  mods.forEach(function (m) {
    var md = 0;
    m.items.forEach(function (i) {
      r.all.push(i);
      if (PROGRESS.done[i.id]) {
        r.done++;
        md++;
        if (PROGRESS.rev[i.id] && PROGRESS.rev[i.id].due <= t) r.due++;
      }
      (i.ex || []).forEach(function (e) {
        r.exT++;
        if (PROGRESS.ex[e.id]) r.exD++;
        if (xrDueOn(e.id, t)) r.due++;
      });
    });
    if (md === m.items.length && md) r.modsDone++;
  });
  return r;
}
function pzLeaf(i, next) {
  var done = !!PROGRESS.done[i.id],
    rv = PROGRESS.rev[i.id],
    exs = i.ex || [],
    t = today();
  var due =
    (done && !!(rv && rv.due <= t)) ||
    exs.some(function (e) {
      return xrDueOn(e.id, t);
    });
  var exd = exs.filter(function (e) {
    return PROGRESS.ex[e.id];
  }).length;
  var cls =
    "pz-leaf" +
    (done ? " done" : "") +
    (due ? " rev" : "") +
    (next ? " next" : "") +
    (i.kind === "project" ? " proj" : "");
  var tip =
    i.id +
    " " +
    i.t +
    (done
      ? " (complete" + (due ? ", review due" : "") + ")"
      : due
        ? " (review due)"
        : next
          ? " next up"
          : "") +
    (exs.length ? ". Exercises " + exd + " of " + exs.length : "");
  return (
    '<button type="button" class="' +
    cls +
    '" data-act="open" data-id="' +
    esc(i.id) +
    '" data-st="' +
    (done ? "done" : next ? "next" : "") +
    '" title="' +
    esc(tip) +
    '" aria-label="' +
    esc(tip) +
    '">' +
    '<span class="mk" aria-hidden="true"></span><span class="bx"><span class="id">' +
    esc(i.id) +
    '</span> <span class="tt">' +
    esc(i.t) +
    "</span>" +
    (exs.length
      ? '<span class="ex" aria-hidden="true">' +
        exs
          .map(function (e) {
            return "<i" + (PROGRESS.ex[e.id] ? ' class="on"' : "") + "></i>";
          })
          .join("") +
        "</span>"
      : "") +
    (next ? ' <span class="tag">Next</span>' : "") +
    "</span></button>"
  );
}
function pzWeek() {
  var t = today(),
    dt = parse(t),
    dow = (dt.getDay() + 6) % 7,
    mon = addDays(t, -dow),
    goal = PROGRESS.wgoal || Math.max(3, (PROGRESS.days || []).length || 5);
  var done = Object.keys(PROGRESS.done).filter(function (k) {
    return PROGRESS.done[k] >= mon && PROGRESS.done[k] <= t;
  }).length;
  var p = Math.min(100, Math.round((done / goal) * 100)),
    r = 50,
    c = 2 * Math.PI * r;
  var days = ["M", "T", "W", "T", "F", "S", "S"]
    .map(function (L, k) {
      var d = addDays(mon, k);
      return (
        '<span><i class="' +
        ((PROGRESS.log[d] || 0) > 0 ? "on" : "") +
        (d === t ? " today" : "") +
        '" title="' +
        d +
        ": " +
        (PROGRESS.log[d] || 0) +
        ' activity"></i>' +
        L +
        "</span>"
      );
    })
    .join("");
  var left = Math.max(0, goal - done),
    msg =
      done >= goal
        ? "Goal reached. Anything more is a bonus."
        : left === 1
          ? "One more lesson to reach this week's goal."
          : left + " more lessons to reach this week's goal.";
  return (
    '<div class="pz-goal"><div class="pz-gring"><svg viewBox="0 0 116 116" aria-hidden="true"><defs><linearGradient id="pzgoal" x1="0" y1="0" x2="1" y2="1"><stop offset="0" style="stop-color:#10B981"/><stop offset="1" style="stop-color:#0EA5E9"/></linearGradient></defs><circle class="bg" cx="58" cy="58" r="' +
    r +
    '" fill="none" stroke-width="12"/><circle class="fg" cx="58" cy="58" r="' +
    r +
    '" fill="none" stroke-width="12" stroke-linecap="round" stroke-dasharray="' +
    c.toFixed(1) +
    '" stroke-dashoffset="' +
    (c * (1 - p / 100)).toFixed(1) +
    '"/></svg>' +
    '<div class="c" role="img" aria-label="' +
    done +
    " of " +
    goal +
    ' lessons this week"><b>' +
    done +
    "/" +
    goal +
    "</b><span>this week</span></div></div>" +
    "<div><h3>Weekly goal</h3><p>" +
    msg +
    '</p><div class="pz-step" role="group" aria-label="Weekly goal"><button type="button" data-act="wgoal" data-v="-1" aria-label="Lower the goal">−</button><span>' +
    goal +
    ' lessons / week</span><button type="button" data-act="wgoal" data-v="1" aria-label="Raise the goal">+</button></div>' +
    '<div class="pz-days" aria-label="Days active this week">' +
    days +
    "</div></div></div>"
  );
}
function pzHeat() {
  var t = today(),
    dt = parse(t),
    dow = (dt.getDay() + 6) % 7,
    weeks = 26,
    start = addDays(t, -dow - 7 * (weeks - 1));
  var cells = "",
    months = "",
    lastM = -1,
    lastW = -9,
    active = 0,
    best = 0;
  for (var w = 0; w < weeks; w++) {
    var wk = addDays(start, 7 * w),
      m = parse(wk).getMonth();
    var lab = m !== lastM && w < weeks - 1 && w - lastW >= 3 && !(w === 0 && parse(wk).getDate() > 21);
    if (lab) lastW = w;
    months += "<span>" + (lab ? parse(wk).toLocaleDateString(undefined, { month: "short" }) : "") + "</span>";
    lastM = m;
    for (var d = 0; d < 7; d++) {
      var day = addDays(wk, d),
        n = PROGRESS.log[day] || 0;
      if (day > t) {
        cells += '<i class="fut"></i>';
        continue;
      }
      if (n > 0) active++;
      best = Math.max(best, n);
      var lv = n === 0 ? "" : n <= 1 ? "l1" : n <= 3 ? "l2" : n <= 6 ? "l3" : "l4";
      cells +=
        '<i class="' +
        lv +
        (day === t ? " now" : "") +
        '" title="' +
        day +
        ": " +
        n +
        (n === 1 ? " item" : " items") +
        '"></i>';
    }
  }
  var stk = typeof calcStreak === "function" ? calcStreak() : 0;
  return (
    '<div class="pz-heat"><div class="dl" aria-hidden="true"><span>Mon</span><span></span><span>Wed</span><span></span><span>Fri</span><span></span><span></span></div>' +
    '<div class="pz-hw"><div class="ml" aria-hidden="true">' +
    months +
    '</div><div class="cells" role="img" aria-label="Activity over the last 26 weeks: ' +
    active +
    ' active days">' +
    cells +
    "</div></div></div>" +
    '<div class="pz-hstats"><span><b>' +
    stk +
    "</b> day streak</span><span><b>" +
    active +
    "</b> active days</span><span><b>" +
    best +
    "</b> best day</span>" +
    '<span class="pz-hleg" aria-hidden="true">Less<i></i><i style="background:color-mix(in srgb,var(--g1,#2563EB) 30%,var(--pz-card))"></i><i style="background:color-mix(in srgb,var(--g1,#2563EB) 55%,var(--pz-card))"></i><i style="background:color-mix(in srgb,var(--g2,#7C3AED) 75%,var(--pz-card))"></i><i style="background:var(--g2,#7C3AED)"></i>More</span></div>'
  );
}
function pzProgress(mods, st, pct, started, trackNext) {
  var ids = st.all.map(function (i) {
      return i.id;
    }),
    dates = ids
      .map(function (id) {
        return PROGRESS.done[id];
      })
      .filter(Boolean);
  var now = new Date(),
    day = function (n) {
      var d = new Date(now);
      d.setDate(d.getDate() - n);
      return isoDate(d);
    };
  var weeks = 8,
    pts = [];
  for (var w = weeks; w >= 0; w--) {
    var cut = day(w * 7);
    pts.push(
      dates.filter(function (d) {
        return d <= cut;
      }).length,
    );
  }
  var week = dates.filter(function (d) {
    return d > day(7);
  }).length;
  var W = 320,
    H = 120,
    pad = 8,
    maxv = Math.max(4, Math.max.apply(null, pts)),
    n = pts.length;
  var xy = pts.map(function (v, k) {
    return [pad + (k * (W - 2 * pad)) / (n - 1), H - pad - (v / maxv) * (H - 2 * pad - 10)];
  });
  var path = "M" + xy[0][0].toFixed(1) + " " + xy[0][1].toFixed(1);
  for (var k = 1; k < n; k++) {
    var p0 = xy[k - 2] || xy[k - 1],
      p1 = xy[k - 1],
      p2 = xy[k],
      p3 = xy[k + 1] || p2;
    var c1x = p1[0] + (p2[0] - p0[0]) / 6,
      c1y = p1[1] + (p2[1] - p0[1]) / 6,
      c2x = p2[0] - (p3[0] - p1[0]) / 6,
      c2y = p2[1] - (p3[1] - p1[1]) / 6;
    c1y = Math.min(H - pad, c1y);
    c2y = Math.min(H - pad, c2y);
    path +=
      " C" +
      c1x.toFixed(1) +
      " " +
      c1y.toFixed(1) +
      " " +
      c2x.toFixed(1) +
      " " +
      c2y.toFixed(1) +
      " " +
      p2[0].toFixed(1) +
      " " +
      p2[1].toFixed(1);
  }
  var area =
    path +
    " L" +
    xy[n - 1][0].toFixed(1) +
    " " +
    (H - pad) +
    " L" +
    xy[0][0].toFixed(1) +
    " " +
    (H - pad) +
    " Z";
  var grid = [0.33, 0.66, 1]
    .map(function (f) {
      var y = (H - pad - f * (H - 2 * pad - 10)).toFixed(1);
      return '<line class="grid" x1="' + pad + '" x2="' + (W - pad) + '" y1="' + y + '" y2="' + y + '"/>';
    })
    .join("");
  var label = function (nd) {
    var d = new Date(now);
    d.setDate(d.getDate() - nd);
    return d.toLocaleDateString(undefined, { month: "short", day: "numeric" });
  };
  var svg =
    '<svg viewBox="0 0 ' +
    W +
    " " +
    H +
    '" preserveAspectRatio="none" role="img" aria-label="Lessons completed over the last 8 weeks: ' +
    pts.join(", ") +
    '"><defs>' +
    '<linearGradient id="pzarea" x1="0" y1="0" x2="0" y2="1"><stop offset="0" style="stop-color:var(--g2,#6366F1);stop-opacity:.35"/><stop offset="1" style="stop-color:var(--g2,#6366F1);stop-opacity:0"/></linearGradient>' +
    '<linearGradient id="pzline" x1="0" y1="0" x2="1" y2="0"><stop offset="0" style="stop-color:var(--g1,#2563EB)"/><stop offset="1" style="stop-color:var(--g2,#7C3AED)"/></linearGradient></defs>' +
    grid +
    '<path class="area" d="' +
    area +
    '"/><path class="line" d="' +
    path +
    '" vector-effect="non-scaling-stroke"/>' +
    "</svg>" +
    xy
      .map(function (p, k) {
        return (
          '<i class="pt' +
          (k === n - 1 ? " last" : "") +
          '" style="left:' +
          ((p[0] / W) * 100).toFixed(2) +
          "%;top:" +
          ((p[1] / H) * 100).toFixed(2) +
          '%" title="' +
          (k === n - 1 ? "Today" : label((n - 1 - k) * 7)) +
          ": " +
          pts[k] +
          ' lessons"></i>'
        );
      })
      .join("");
  var meter = mods
    .map(function (m) {
      var mn = m.items.length,
        d = m.items.filter(function (i) {
          return PROGRESS.done[i.id];
        }).length,
        cur = trackNext && m.items.indexOf(trackNext) >= 0;
      return (
        '<button type="button" style="flex-grow:' +
        mn +
        ";--p:" +
        (mn ? Math.round((d / mn) * 100) : 0) +
        '%"' +
        (cur ? ' class="cur"' : "") +
        ' data-act="mapjump" data-v="' +
        m.id +
        '" title="' +
        esc(m.n + " " + m.t + ": " + d + " of " + mn + " lessons") +
        '" aria-label="' +
        esc(m.n + " " + m.t + ": " + d + " of " + mn + " lessons") +
        '"><i></i></button>'
      );
    })
    .join("");
  return (
    '<div class="pz-prog"><div class="pz-kpi"><div class="big"><b>' +
    pct +
    "%</b><span>complete</span>" +
    '<span class="pz-delta' +
    (week ? "" : " flat") +
    '">' +
    (week ? "↑ +" + week + " this week" : "No lessons this week") +
    "</span></div>" +
    '<div class="of"><b>' +
    st.done +
    "</b> of " +
    st.all.length +
    " lessons</div></div>" +
    '<div class="pz-chart"><div class="plot">' +
    svg +
    "</div>" +
    (dates.length
      ? ""
      : '<div class="empty">Your progress curve starts with your first finished lesson.</div>') +
    '<div class="xl"><span>' +
    label(weeks * 7) +
    "</span><span>" +
    label((weeks * 7) / 2) +
    "</span><span>Today</span></div></div>" +
    '<div class="pz-meter" role="group" aria-label="Modules">' +
    meter +
    "</div>" +
    '<div class="pz-chips"><span><i style="background:var(--pz-green)"></i><b>' +
    st.modsDone +
    '</b> complete</span><span><i style="background:var(--pz-sky)"></i><b>' +
    started +
    '</b> in progress</span><span><i style="background:var(--pz-line)"></i><b>' +
    (mods.length - st.modsDone - started) +
    '</b> not started</span><span style="margin-left:auto">One bar per module</span></div></div>'
  );
}
function viewMap() {
  var tr = PROGRESS.mapTrack || PROGRESS.track || "F",
    mods = TRACK1_MODULES.filter(function (m) {
      return m.track === tr;
    });
  var st = pzStats(mods),
    pct = st.all.length ? Math.round((st.done / st.all.length) * 100) : 0;
  var nx = nextItem(),
    trackNext = st.all.find(function (i) {
      return !PROGRESS.done[i.id];
    });
  var name = (document.querySelector(".bname") || {}).textContent || "Course";
  var started = mods.filter(function (m) {
    var d = m.items.filter(function (i) {
      return PROGRESS.done[i.id];
    }).length;
    return d && d < m.items.length;
  }).length;
  var fact = function (ic, b, s) {
    return (
      '<div class="pz-fact"><span class="pz-ico" aria-hidden="true">' +
      PZ_ICON[ic] +
      "</span><div><b>" +
      b +
      "</b> <span>" +
      s +
      "</span></div></div>"
    );
  };
  var tracks = ["F", "A", "P"]
    .filter(function (k) {
      return TRACK1_MODULES.some(function (m) {
        return m.track === k;
      });
    })
    .map(function (k) {
      var its = [];
      TRACK1_MODULES.forEach(function (m) {
        if (m.track === k) its = its.concat(m.items);
      });
      var d = its.filter(function (i) {
        return PROGRESS.done[i.id];
      }).length;
      return (
        '<button type="button" data-act="maptrack" data-v="' +
        k +
        '" aria-pressed="' +
        (tr === k) +
        '">' +
        esc(trackName(k).replace(/^Track \d+ · /, "")) +
        " <small>" +
        (its.length ? Math.round((d / its.length) * 100) : 0) +
        "%</small></button>"
      );
    })
    .join("");
  var h =
    '<div class="pz">' +
    '<div class="pz-head"><div><h1 class="pz-title">' +
    esc(name) +
    '</h1><div class="pz-sub">' +
    esc(trackName(tr)) +
    "</div></div>" +
    '<div class="pz-facts">' +
    fact("book", st.done + "/" + st.all.length, "lessons complete") +
    fact("pen", st.exD + "/" + st.exT, "exercises done") +
    fact("layers", st.modsDone + "/" + mods.length, "modules complete") +
    fact("redo", st.due, st.due === 1 ? "review due today" : "reviews due today") +
    "</div></div>" +
    '<div class="pz-tracks" role="group" aria-label="Track"><span class="pz-ico" aria-hidden="true">' +
    PZ_ICON.route +
    '</span><b style="margin-right:4px">Tracks:</b>' +
    tracks +
    "</div>" +
    '<div class="pz-grid2"><section class="pz-sec"><div class="pz-tab"><h2 class="pz-th">You are here</h2></div><div class="pz-here">' +
    '<div class="pz-ring"><div>' +
    (trackNext ? esc(trackNext.id) + "<small>next lesson</small>" : "Done!<small>track complete</small>") +
    "</div></div>" +
    "<div>" +
    (trackNext
      ? "<h3>Up next</h3><p>" +
        esc(trackNext.t) +
        '</p><button type="button" class="pz-btn" data-act="open" data-id="' +
        esc(trackNext.id) +
        '">Open the lesson →</button>'
      : "<h3>Track complete</h3><p>Every lesson in this track is done. Pick another track above.</p>") +
    '<h3 style="margin-top:16px">Reviews</h3><p>' +
    (st.due
      ? st.due + " review" + (st.due > 1 ? "s" : "") + " due today. The lessons are marked yellow below."
      : "Nothing due today. Finished lessons come back for review on a schedule.") +
    "</p></div>" +
    "</div></section>" +
    '<section class="pz-sec"><div class="pz-tab"><h2 class="pz-th">Progress</h2></div>' +
    pzProgress(mods, st, pct, started, trackNext) +
    "</section></div>" +
    '<div class="pz-grid2"><section class="pz-sec"><div class="pz-tab"><h2 class="pz-th">This week</h2></div>' +
    pzWeek() +
    '</section><section class="pz-sec"><div class="pz-tab"><h2 class="pz-th">Activity</h2></div>' +
    pzHeat() +
    "</section></div>" +
    '<section class="pz-sec"><div class="pz-tab"><h2 class="pz-th">Modules</h2></div><div class="pz-badges">' +
    mods
      .map(function (m, k) {
        var n = m.items.length,
          d = m.items.filter(function (i) {
            return PROGRESS.done[i.id];
          }).length,
          p = n ? Math.round((d / n) * 100) : 0;
        var cur = trackNext && m.items.indexOf(trackNext) >= 0;
        return (
          '<button type="button" class="pz-badge' +
          (d === n && n ? " done" : "") +
          (cur ? " cur" : "") +
          '" data-act="mapjump" data-v="' +
          m.id +
          '" style="--c:' +
          PZ_RINGS[k % PZ_RINGS.length] +
          ";--p:" +
          p +
          '%" title="' +
          esc(m.n + " " + m.t + ": " + d + " of " + n + " lessons") +
          '"><span class="rg"><span><b>' +
          esc(m.n) +
          "</b><small>" +
          d +
          "/" +
          n +
          '</small></span></span><span class="cap">' +
          esc(m.t) +
          "</span></button>"
        );
      })
      .join("") +
    "</div></section>" +
    '<section class="pz-sec" style="margin-bottom:0"><div class="pz-tab"><h2 class="pz-th">Roadmap</h2></div>' +
    '<div class="pz-legend"><span><i style="background:var(--pz-green)"></i>Complete</span><span><i style="background:var(--pz-org)"></i>Next lesson</span><span><i style="background:var(--pz-yel)"></i>Review due</span><span><i style="background:transparent;box-shadow:inset 0 0 0 2px var(--pz-sub)"></i>Not started</span></div>' +
    '<div class="pz-road"><svg class="pz-lines" aria-hidden="true"></svg><div class="pz-cap"><b>' +
    pct +
    "%</b><small>" +
    esc(trackName(tr).split(" · ")[0]) +
    "</small></div>";
  mods.forEach(function (m, k) {
    var n = m.items.length,
      d = m.items.filter(function (i) {
        return PROGRESS.done[i.id];
      }).length,
      p = n ? Math.round((d / n) * 100) : 0;
    var first =
      m.items.find(function (i) {
        return !PROGRESS.done[i.id];
      }) || m.items[0];
    var cur = trackNext && m.items.indexOf(trackNext) >= 0;
    var half = Math.ceil(n / 2),
      L = m.items.slice(0, half),
      R = m.items.slice(half);
    var side = function (list, c) {
      return list.length
        ? '<div class="pz-side ' +
            c +
            '">' +
            list
              .map(function (i) {
                return pzLeaf(i, nx && nx.id === i.id);
              })
              .join("") +
            "</div>"
        : "";
    };
    var s = d === n && n ? "done" : d ? "part" : "todo";
    h +=
      '<div class="pz-row" id="map-' +
      m.id +
      '" data-st="' +
      s +
      '">' +
      side(L, "l") +
      '<button type="button" class="pz-node ' +
      s +
      (cur ? " cur" : "") +
      '" style="--c:' +
      PZ_RINGS[k % PZ_RINGS.length] +
      '" data-act="open" data-id="' +
      esc(first.id) +
      '" title="' +
      esc(m.n + " " + m.t + ": " + d + " of " + n + " lessons complete") +
      '">' +
      '<span class="dot">' +
      esc(m.n) +
      '</span><span style="min-width:0;flex:1"><span class="nt">' +
      esc(m.t) +
      '</span><span class="nc">' +
      (s === "done" ? "✓ Complete" : d + " of " + n + " lessons") +
      '</span><span class="nb"><i style="width:' +
      p +
      '%"></i></span></span></button>' +
      side(R, "r") +
      "</div>";
  });
  h +=
    '<div class="pz-cap end"><b>' +
    (st.done === st.all.length && st.all.length ? "★" : st.all.length - st.done) +
    "</b><small>" +
    (st.done === st.all.length && st.all.length ? "done" : "to go") +
    "</small></div></div></section></div>";
  return h;
}
function mapDraw() {
  var road = document.querySelector(".pz-road"),
    svg = road && road.querySelector(".pz-lines");
  if (!svg) return;
  var box = road.getBoundingClientRect(),
    W = box.width,
    H = road.scrollHeight;
  svg.setAttribute("viewBox", "0 0 " + W + " " + H);
  svg.setAttribute("width", W);
  svg.setAttribute("height", H);
  var rel = function (el) {
    var r = el.getBoundingClientRect();
    return {
      l: r.left - box.left,
      r: r.right - box.left,
      t: r.top - box.top,
      b: r.bottom - box.top,
      cx: (r.left + r.right) / 2 - box.left,
      cy: (r.top + r.bottom) / 2 - box.top,
    };
  };
  var narrow = W < 700,
    out = [];
  var cap = rel(road.querySelector(".pz-cap")),
    end = rel(road.querySelector(".pz-cap.end"));
  var spineX = narrow ? cap.cx : W / 2;
  road.querySelectorAll(".pz-row").forEach(function (row) {
    var node = row.querySelector(".pz-node");
    if (!node) return;
    var n = rel(node);
    row.querySelectorAll(".pz-leaf").forEach(function (leaf) {
      var f = rel(leaf),
        cls = "br" + (leaf.dataset.st ? " " + leaf.dataset.st : ""),
        d;
      var elbow = function (x1, y1, xm, y2, x2) {
        var dy = y2 - y1,
          r = Math.min(10, Math.abs(dy) / 2, Math.abs(xm - x1), Math.abs(x2 - xm));
        if (Math.abs(dy) < 1) return "M" + x1 + " " + y1 + " H" + x2;
        var sx = xm > x1 ? 1 : -1,
          sy = dy > 0 ? 1 : -1,
          ex = x2 > xm ? 1 : -1;
        return (
          "M" +
          x1 +
          " " +
          y1 +
          " H" +
          (xm - sx * r) +
          " Q" +
          xm +
          " " +
          y1 +
          " " +
          xm +
          " " +
          (y1 + sy * r) +
          " V" +
          (y2 - sy * r) +
          " Q" +
          xm +
          " " +
          y2 +
          " " +
          (xm + ex * r) +
          " " +
          y2 +
          " H" +
          x2
        );
      };
      if (narrow) {
        var x0 = n.l + 18,
          r0 = Math.min(10, Math.abs(f.cy - n.b));
        d =
          "M" +
          x0 +
          " " +
          n.b +
          " V" +
          (f.cy - r0) +
          " Q" +
          x0 +
          " " +
          f.cy +
          " " +
          (x0 + r0) +
          " " +
          f.cy +
          " H" +
          f.l;
      } else if (f.r <= n.l) {
        d = elbow(n.l, n.cy, (n.l + f.r) / 2, f.cy, f.r);
      } else {
        d = elbow(n.r, n.cy, (n.r + f.l) / 2, f.cy, f.l);
      }
      out.push('<path class="' + cls + '" d="' + d + '"/>');
    });
  });
  svg.innerHTML =
    '<defs><linearGradient id="pzspine" gradientUnits="userSpaceOnUse" x1="' +
    spineX +
    '" y1="' +
    cap.cy +
    '" x2="' +
    spineX +
    '" y2="' +
    end.cy +
    '"><stop offset="0" style="stop-color:var(--g1,#2563EB)"/><stop offset=".5" style="stop-color:var(--g2,#7C3AED)"/><stop offset="1" style="stop-color:#0EA5E9"/></linearGradient></defs><path class="sp" d="M' +
    spineX +
    " " +
    cap.cy +
    " V" +
    end.cy +
    '"/>' +
    out.join("");
}
var mapResizeT = 0;
window.addEventListener("resize", function () {
  clearTimeout(mapResizeT);
  mapResizeT = setTimeout(function () {
    if (currentView() === "map") mapDraw();
  }, 120);
});
if (document.fonts && document.fonts.ready)
  document.fonts.ready.then(function () {
    if (currentView() === "map") mapDraw();
  });
document.addEventListener("click", function (ev) {
  var g = ev.target.closest && ev.target.closest('[data-act="wgoal"]');
  if (g) {
    var cur = PROGRESS.wgoal || Math.max(3, (PROGRESS.days || []).length || 5);
    PROGRESS.wgoal = Math.max(1, Math.min(30, cur + Number(g.dataset.v)));
    save();
    render();
    return;
  }
  var b = ev.target.closest && ev.target.closest('[data-act="maptrack"],[data-act="mapjump"]');
  if (!b) return;
  if (b.dataset.act === "maptrack") {
    PROGRESS.mapTrack = b.dataset.v;
    save();
    render();
    window.scrollTo({ top: 0 });
    return;
  }
  var row = document.getElementById("map-" + b.dataset.v);
  if (row) row.scrollIntoView({ behavior: "smooth", block: "center" });
});
/* MAP:END */
