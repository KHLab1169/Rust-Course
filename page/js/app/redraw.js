/* Keeping the learner's place when a lesson is redrawn: the editors stay as they are (with their
   cursor and undo history), and the keyboard focus comes back to where it was. Also announce(), for
   screen readers. Part of the app's shared scope: course.json sets the order. */
/* ================= redraw without losing the learner's place ================= */
// Replace what is in a lesson's body with new HTML, except its editors. An element that leaves the page,
// even for a moment, loses its undo history, so everything around the editors is exchanged instead.
function redrawBody(body, html) {
  var fresh = document.createElement("div");
  fresh.innerHTML = html;
  var keep = keptParts(body, fresh);
  exchange(body, fresh, keep);
  keep.editors.forEach(function (ta) {
    ta.setAttribute("data-cm", "kept"); // enhanceEditors() gives it its toolbar again
  });
}
// The editors and "Try it" boxes that are also in the new HTML, and the elements around them:
// mates has the old element for each new one, whole the old ones to leave alone.
function keptParts(body, fresh) {
  var mates = new Map(),
    whole = new Set(),
    editors = [];
  body.querySelectorAll("textarea.code-ed, textarea.try-ed").forEach(function (ta) {
    var isEditor = ta.classList.contains("code-ed"),
      twin = fresh.querySelector('textarea[id="' + ta.id + '"]');
    if (!twin || (isEditor && twin.value !== ta.value)) return;
    var part = isEditor ? ta.closest(".cm") || ta : ta.closest(".tryit"),
      newPart = isEditor ? twin : twin.closest(".tryit");
    var chain = [],
      a = part,
      b = newPart;
    while (a && b && a !== body && b !== fresh) {
      if (a !== part && a.tagName !== b.tagName) return;
      if (mates.has(b) && mates.get(b) !== a) return;
      chain.push([a, b]);
      a = a.parentNode;
      b = b.parentNode;
    }
    if (a !== body || b !== fresh) return;
    chain.forEach(function (pair) {
      mates.set(pair[1], pair[0]);
    });
    whole.add(part);
    if (isEditor) editors.push(ta);
  });
  return { mates: mates, whole: whole, editors: editors };
}
function exchange(old, fresh, keep) {
  var next = old.firstChild;
  function dropUntil(stop) {
    while (next && next !== stop) {
      var after = next.nextSibling;
      next.remove();
      next = after;
    }
  }
  Array.from(fresh.childNodes).forEach(function (child) {
    var mate = keep.mates.get(child);
    if (mate && mate.parentNode === old) dropUntil(mate);
    if (!mate || next !== mate) {
      old.insertBefore(child, next);
      return;
    }
    next = mate.nextSibling;
    if (keep.whole.has(mate)) return;
    copyAttributes(mate, child);
    exchange(mate, child, keep);
  });
  dropUntil(null);
}
function copyAttributes(old, fresh) {
  var inInterview = old.classList.contains("iv-on"); // the problem on show; the others are hidden
  Array.from(old.attributes).forEach(function (a) {
    if (!fresh.hasAttribute(a.name)) old.removeAttribute(a.name);
  });
  Array.from(fresh.attributes).forEach(function (a) {
    if (old.getAttribute(a.name) !== a.value) old.setAttribute(a.name, a.value);
  });
  if (inInterview) old.classList.add("iv-on");
}

/* ---------- keyboard focus ---------- */
// A button that is switched off while it works (Submit) can't hold the focus: { body, at, place } until
// it can again. `at` is the element that has the focus meanwhile.
var focusWaiting = null;
// Where the focus is in a lesson's body, in a form that survives a redraw. Null if it is elsewhere.
function focusPlace(body) {
  var el = document.activeElement;
  if (focusWaiting) {
    var waiting = focusWaiting;
    focusWaiting = null;
    if (waiting.body === body && (el === waiting.at || el === document.body)) return waiting.place;
  }
  if (!el || el === body || !body.contains(el)) return null;
  var path = [];
  for (var x = el; x !== body; x = x.parentNode) path.unshift(Array.from(x.parentNode.children).indexOf(x));
  var selector = el.id ? '[id="' + CSS.escape(el.id) + '"]' : "";
  if (!selector && Object.keys(el.dataset).length)
    selector =
      el.tagName.toLowerCase() +
      Array.from(el.attributes)
        .filter(function (a) {
          return /^data-/.test(a.name);
        })
        .map(function (a) {
          return "[" + a.name + '="' + CSS.escape(a.value) + '"]';
        })
        .join("");
  return { selector: selector, path: path };
}
function isShown(el) {
  return !!el && el.getClientRects().length > 0;
}
function restoreFocus(body, place) {
  var now = document.activeElement;
  if (!place || (now && now !== document.body)) return;
  var target = place.selector ? body.querySelector(place.selector) : null;
  if (isShown(target) && !target.disabled) {
    target.focus({ preventScroll: true });
    return;
  }
  // It is gone (the last hint) or off for now: stay in the same spot, so that Tab goes on from there.
  var spot = body;
  place.path.every(function (index) {
    var child = spot.children[index];
    if (!isShown(child) || child.disabled) return false;
    spot = child;
    return true;
  });
  if (!spot.hasAttribute("tabindex")) spot.setAttribute("tabindex", "-1");
  spot.focus({ preventScroll: true });
  if (target && target.disabled) focusWaiting = { body: body, at: spot, place: place };
}
// Give the focus to the first of these that is on show.
function focusFirst(elements) {
  var el = elements.find(isShown);
  if (el) el.focus({ preventScroll: true });
}

/* ---------- screen readers ---------- */
function announce(text) {
  var el = document.getElementById("announce");
  if (!el) {
    el = document.createElement("div");
    el.id = "announce";
    el.className = "sr-only";
    el.setAttribute("role", "status");
    document.body.appendChild(el);
  }
  // Emptied first, so that the same result twice is read twice.
  el.textContent = "";
  setTimeout(function () {
    el.textContent = text;
  }, 100);
}
// The result of a submit that didn't pass. A pass already shows (and so announces) a toast.
function announceResult(eid) {
  var r = RUNOUT[eid];
  if (!r) return;
  if (r.err) {
    var lines = r.err.trim().split("\n");
    announce("No test result. " + (/^Traceback/.test(lines[0]) ? lines[lines.length - 1] : lines[0]));
    return;
  }
  var failed = (r.tests || []).filter(function (t) {
    return !t.ok;
  });
  if (failed.length)
    announce(
      r.tests.length -
        failed.length +
        " of " +
        r.tests.length +
        " tests passed. First to fail: " +
        failed[0].name,
    );
}
