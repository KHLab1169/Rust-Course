#!/bin/sh
# Add the Rust Course to your Linux app menu (and remove it with: sh install-linux.sh --remove).
# The menu entry starts the course without a terminal window and opens it in your browser.
# Right-click the entry (or use its menu actions) for "Stop the course".
set -e
DIR="$(cd "$(dirname "$0")" && pwd)"
APPS="${XDG_DATA_HOME:-$HOME/.local/share}/applications"
FILE="$APPS/rust-course.desktop"
if [ "$1" = "--remove" ]; then
  rm -f "$FILE"; echo "Removed the Rust Course from the app menu."; exit 0
fi
[ -f "$DIR/start.py" ] || { echo "start.py isn't next to this script in $DIR. Keep the course folder together."; exit 1; }
command -v python3 >/dev/null 2>&1 || { echo "python3 is needed. Install it with your package manager first."; exit 1; }
mkdir -p "$APPS"
cat > "$FILE" <<DESK
[Desktop Entry]
Type=Application
Name=Rust Course
Comment=Self-paced course with exercises, works offline
Exec=python3 "$DIR/start.py"
Path=$DIR
Icon=$DIR/icon.svg
Terminal=false
Categories=Education;Development;
Actions=stop;

[Desktop Action stop]
Name=Stop the course
Exec=python3 "$DIR/start.py" --stop
DESK
chmod +x "$FILE"
command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database "$APPS" >/dev/null 2>&1 || true
echo "Added \"Rust Course\" to your app menu. If you move this folder, run this script again."
