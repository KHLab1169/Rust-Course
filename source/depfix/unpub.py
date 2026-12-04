"""Practice before lesson 7.2 (modules and privacy) doesn't use pub: the hidden tests sit in a child
module, which can see private items anyway."""
import re, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from specedit import D, blocks

def num(lid):
    try:
        return tuple(int(x) for x in lid.split("."))
    except ValueError:
        return None

changed = []
for f in sorted(os.listdir(D)):
    if not f.startswith("rs_practice"):
        continue
    p = os.path.join(D, f); t = open(p, encoding="utf-8").read()
    out, last = [], 0
    for a, b, lid, title in blocks(t):
        n = num(lid)
        blk = t[a:b]
        if n and n < (7, 2) and re.search(r"\bpub\s", blk):
            blk = re.sub(r"\bpub(\(crate\))?\s+(?=[A-Za-z_])", "", blk)
            changed.append(f"{lid} {title}")
        out.append(t[last:a]); out.append(blk); last = b
    out.append(t[last:])
    open(p, "w", encoding="utf-8").write("".join(out))
print(len(changed), "blocks:", "; ".join(changed))
