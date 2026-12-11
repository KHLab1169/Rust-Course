/* Claude as TA: whether it's available, its error messages, and the prompts for reviewing code
   and answering questions. Also exInfo() and GRADE, the exercise lookups most later files use.
   Part of the app's shared scope: course.json sets the order. */
/* ================= Claude as TA ================= */
var SAMPLE = null,
  taChats = {};
function taAvailable() {
  return !!SAMPLE && !PROGRESS.taOff;
}
function taErr(e) {
  var c = e && e.code;
  if (
    c === "not_granted" ||
    c === "sampling_disabled" ||
    c === "not_declared" ||
    c === "capability_disabled" ||
    c === "capability_removed"
  ) {
    PROGRESS.taOff = 1;
    save();
    return "The TA isn't available in this view, so TA features are now hidden.";
  }
  if (c === "rate_limited") return "Too many requests right now. Try again in a minute.";
  if (c === "session_expired") return "Sign in again to use the TA.";
  if (c === "invalid_json") return "The TA's answer couldn't be read. Try again.";
  if (c === "cancelled") return "";
  if (c === "local")
    return (
      "The local TA (" + TA_LOCAL + ") couldn't answer: " + (e.message || "") + ". Is Ollama still running?"
    );
  return "The TA couldn't answer just now. Try again.";
}
function exInfo(eid) {
  for (var i = 0; i < ITEMS.length; i++) {
    var it = ITEMS[i];
    for (var k = 0; k < it.ex.length; k++)
      if (it.ex[k].id === eid) return { it: it, e: it.ex[k], c: exerciseContent(it.id, eid) };
  }
  return null;
}
var GRADE = (window.PYCC_CONTENT || {}).grade || {};
function taReviewPrompt(info, code, tests) {
  var lvl = LEVELS[info.it.lv];
  return (
    "You are a supportive but rigorous teaching assistant for a university-style Rust course. Grade a student's exercise submission.\n\n" +
    "Course level of this lesson: " +
    info.it.lv +
    "/5 (" +
    lvl +
    "). Lesson: " +
    info.it.id +
    " " +
    info.it.t +
    " - " +
    info.it.learn +
    "\n" +
    "Exercise: " +
    info.e.t +
    " - " +
    info.e.p +
    "\n\n" +
    "Reference solution (for your calibration only; never paste it or large parts of it):\n" +
    (info.c && info.c.solution ? info.c.solution.slice(0, 6000) : "(none)") +
    "\n\n" +
    "Automated test results: " +
    (tests || "not run") +
    "\n\n" +
    "Student submission:\n<<<\n" +
    code.slice(0, 12000) +
    "\n>>>\n\n" +
    "Grade against this rubric, each 0-5: correctness (does it do what the exercise asks), readability (names, structure, comments appropriate to the level), robustness (edge cases, input handling), idiomatic (idiomatic Rust for the level, such as borrowing instead of cloning and Result instead of panics; do not penalise a beginner for not using features not yet taught). " +
    "Score is 0-100, weighting correctness most. If the submission is empty or unrelated, score 0.\n" +
    'Reply with only a JSON object: {"score": 0-100, "rubric": {"correctness": 0-5, "readability": 0-5, "robustness": 0-5, "idiomatic": 0-5}, "summary": "one sentence", "strengths": ["..."], "improvements": ["specific, actionable, max 3"], "next_step": "one concrete thing to try"}'
  );
}
function taAskPrompt(it, history) {
  var c = lessonContent(it.id),
    ex = c && c.example ? c.example.code.slice(0, 2500) : "";
  var rules =
    "You are the teaching assistant for lesson " +
    it.id +
    ' "' +
    it.t +
    '" of a university-style Rust course (' +
    trackName(it.mod.track) +
    ", module " +
    it.mod.n +
    " " +
    it.mod.t +
    ", difficulty " +
    it.lv +
    "/5).\n" +
    "Lesson summary: " +
    it.learn +
    "\nExercises: " +
    it.ex
      .map(function (e) {
        return e.t + ": " + e.p;
      })
      .join(" | ") +
    "\nWorked example from the lesson:\n" +
    ex +
    "\n\n" +
    "Answer the student's questions about this lesson clearly and briefly, at their level. Prefer explanations, small examples and hints over complete exercise solutions; give a full solution only if the student explicitly asks for it after trying. Use plain text with short code blocks.";
  return [{ role: "user", content: rules }].concat(history);
}
