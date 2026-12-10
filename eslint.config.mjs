// ESLint for the course's JavaScript. The page's scripts are classic scripts that tools/build.py puts
// into one page, where they share one global scope: a function defined in core.js is used by calm.js.
// So top-level names count as used, and names from the other scripts are not reported as undefined
// (no-undef stays off for them; the smoke and browser checks catch a misspelled global at run time).
import js from "@eslint/js";
import globals from "globals";

export default [
  {
    ignores: ["node_modules/", "pyodide/", "vendor/", "page/vendor/", "build/", "index.html", "py-worker.js"],
  },
  js.configs.recommended,
  {
    files: ["page/js/**/*.js", "voice-worker.js"],
    languageOptions: {
      ecmaVersion: 2022,
      sourceType: "script",
      globals: { ...globals.browser, ...globals.worker },
    },
    rules: {
      "no-undef": "off",
      "no-empty": ["error", { allowEmptyCatch: true }],
      // Later scripts extend earlier functions by wrapping them (var _doRun = doRun; doRun = function ...).
      "no-func-assign": "off",
      "no-unused-vars": ["error", { vars: "local", args: "none", caughtErrors: "none" }],
    },
  },
  {
    files: ["page/worker/*.js"],
    languageOptions: {
      sourceType: "module",
      globals: { ...globals.worker, __GRADER_SOURCE__: "readonly", __PRO_NOTES_SOURCE__: "readonly" },
    },
  },
  {
    files: ["tools/**/*.js"],
    languageOptions: { sourceType: "commonjs", globals: { ...globals.node, ...globals.browser } },
    rules: { "no-unused-vars": ["error", { args: "none", caughtErrors: "none" }] },
  },
];
