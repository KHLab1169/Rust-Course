# 0004: Progress lives in the browser, with a file copy in the offline app

**Status:** accepted

## Context

Learners need their progress to survive closing the browser, and ideally clearing browser data or
moving to another computer. The course has no backend of its own and no accounts.

## Decision

- Progress is saved in the browser's `localStorage` after every change.
- Online, it also syncs to the learner's account through Claude.
- In the offline app it is also written to `my-progress.json` in the course folder (with
  `my-progress.bak.json` as the previous copy); when the two differ, the newer one wins.
- **Grades → Back up your progress** exports and imports a file, to move between computers or between
  the online and offline versions. An import checks every field and asks before it replaces anything.

## Alternatives

- **A server with accounts:** sync everywhere, but costs money, holds personal data and doesn't work
  offline.
- **Browser storage only:** simplest, but clearing browser data would lose everything offline.

## Consequences

- No personal data leaves the learner's computer, apart from Claude's own sync online.
- Two open tabs, older saved files and hostile import files must all be handled (see
  `tools/progress_check.js`); a failed save to disk shows in the header.
- The progress file format must stay readable by newer versions.
