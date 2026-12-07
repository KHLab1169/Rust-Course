#!/bin/bash
# Double-click this file to start the course (on macOS, or a Linux file manager that runs scripts).
# It runs start.py from the folder this file is in, so the course works wherever it was unzipped.

# Keep the window open on an error, so the message can be read before it closes.
fail() {
  echo "$1"
  read -r -p "Press Enter to close this window."
  exit 1
}

# BASH_SOURCE[0] is this file's own path, however it was started (double-click, terminal, symlink folder).
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)" || fail "Couldn't open the folder this file is in."
[ -f "$here/start.py" ] || fail "start.py isn't next to this file in $here. Keep the course folder together."
command -v python3 >/dev/null 2>&1 || fail "Python 3 isn't installed. Get it from https://www.python.org/downloads/"

cd "$here" || fail "Couldn't open $here."
python3 start.py "$@" || fail "The course stopped with an error (see above)."
