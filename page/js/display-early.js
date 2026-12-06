/* Apply display settings before anything is drawn, so there is no bright flash. */
(function () {
  var d = { theme: "dark", size: "m", focus: true };
  try {
    var v = JSON.parse(localStorage.getItem("course-display") || "null");
    if (v) for (var k in v) d[k] = v[k];
  } catch (e) {}
  window.DISPLAY = d;
  var r = document.documentElement;
  if (d.theme === "bright") {
    r.removeAttribute("data-calm");
    r.removeAttribute("data-theme");
  } else {
    r.setAttribute("data-calm", d.theme);
    r.setAttribute("data-theme", d.theme === "sepia" ? "light" : "dark");
  }
  r.setAttribute("data-size", d.size);
})();
