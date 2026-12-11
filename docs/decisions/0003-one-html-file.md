# 0003: The page is built into one self-contained HTML file

**Status:** accepted

## Context

The course has to run in three places: as a page inside Claude, as a downloaded folder served by the
offline app, and from a GitHub release package. Online hosting of the page allows a single HTML file.

## Decision

`tools/build.py` renders `page/template.html.j2` with Jinja2 and inlines all styles, scripts and the
whole course (as JSON) into one `index.html`, which is committed. The Python course also builds
`py-worker.js`. Large files (fonts, and Pyodide in the Python course) sit next to it in the offline package.

## Alternatives

- **A bundler and a JS framework** (Vite, React): better tooling for a large app, but a Node build
  step for every change and a dependency tree to keep up to date.
- **Many files served separately:** simpler to edit, but can't be hosted where only one file is allowed.

## Consequences

- One file to publish; the offline package works straight after unpacking.
- The source stays split by area in `page/`; CI checks that the committed `index.html` matches a
  fresh build, so it is never edited by hand.
- The file is large (about 6 MB), most of it the course content.
- The app is plain JavaScript in a few large files; issues #10 and #11 cover splitting `core.js` and
  clearer names.
