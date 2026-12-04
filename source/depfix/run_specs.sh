#!/bin/sh
# Replays every dependency-order edit on the practice specs, starting from the versions in commit dea4e2e
# (before this change). The specs in the repo already contain the result; this is the record of how.
set -e
cd "$(dirname "$0")/.."
for f in rs_practice1.py rs_practice2.py rs_practice3.py; do git show dea4e2e:source/specs/$f > specs/$f; done
python3 depfix/ch1_3.py
sed -i "s/\\\\'\\\\'\\\\'/'''/g" specs/rs_practice1.py
python3 depfix/unpub.py
python3 depfix/ch4_7.py
python3 depfix/ch8_15.py
