"""Fixes from gap_audit_rs.py --all: explain Pin (17.2c) and an empty Error impl (21.3b) where they first appear.
usage: python3 track_late_fix.py page.html   (idempotent; also updates specs/rs_practice4.py and content yaml if found)"""
import glob, json, os, sys
HERE = os.path.dirname(os.path.abspath(__file__))
EDITS = {
    ("17.2", "17.2c", 0): ("poll receives self: Pin<&mut Self>; you can still change fields with self.polls += 1.",
                           "poll receives self: Pin<&mut Self>. Pin (lesson 17.4) only promises the future won't move in memory; the Future trait requires it, and you can still change fields with self.polls += 1."),
    ("21.3", "21.3b", 1): ("impl std::fmt::Display for PoolCreationError and an empty impl std::error::Error for PoolCreationError {}.",
                           "impl std::fmt::Display for PoolCreationError, then an empty impl std::error::Error for PoolCreationError {}. That empty impl is all it takes to make it a standard error type that ? and Box<dyn Error> accept."),
}


def main(path):
    s = open(path, encoding="utf-8").read()
    t = '<script type="application/json" id="pycc-content">'
    a = s.index(t) + len(t); b = s.index("</script>", a)
    c = json.loads(s[a:b])
    for (lid, eid, k), (old, new) in EDITS.items():
        h = c["lessons"][lid]["exercises"][eid]["hints"]
        if h[k] == old:
            h[k] = new
    s = s[:a] + json.dumps(c, ensure_ascii=False, separators=(",", ":")).replace("<", "\\u003c") + s[b:]
    open(path, "w", encoding="utf-8").write(s)
    for f in glob.glob(os.path.join(HERE, "specs", "*.py")) + glob.glob(os.path.join(HERE, "content", "*.yaml")):
        src = open(f, encoding="utf-8").read(); orig = src
        for (_, _, _), (old, new) in EDITS.items():
            src = src.replace(json.dumps(old), json.dumps(new)).replace(old, new)
        if src != orig:
            open(f, "w", encoding="utf-8").write(src); print("updated", os.path.relpath(f, HERE))
    print("hint fixes applied to", path)


if __name__ == "__main__":
    main(sys.argv[1])
