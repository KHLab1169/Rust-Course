"""Small helpers for editing the Rust course page in place (content JSON and the lesson list M)."""
import json, re

T = '<script type="application/json" id="pycc-content">'


class Page:
    def __init__(self, path):
        self.path = path
        self.s = open(path, encoding="utf-8").read()
        a = self.s.index(T) + len(T); b = self.s.index("</script>", a)
        self.c = json.loads(self.s[a:b])
        a = self.s.index("\nvar M=") + 7; b = self.s.index(';\nM.forEach(function(m){m.track="F"')
        self.M = json.loads(self.s[a:b])

    def save(self):
        s = self.s
        a = s.index(T) + len(T); b = s.index("</script>", a)
        s = s[:a] + json.dumps(self.c, ensure_ascii=False, separators=(",", ":")).replace("<", "\\u003c") + s[b:]
        a = s.index("\nvar M=") + 7; b = s.index(';\nM.forEach(function(m){m.track="F"')
        s = s[:a] + json.dumps(self.M, ensure_ascii=False, separators=(",", ":")) + s[b:]
        open(self.path, "w", encoding="utf-8").write(s)

    # ---- worked examples (n counts like the page: the first example is 1, deep examples start at 2)
    def ex(self, lid, n):
        return self.c["deep"][lid]["examples"][n - 2]

    def ex_by_title(self, lid, title):
        for x in self.c["deep"][lid]["examples"]:
            if x.get("title") == title:
                return x
        return None

    def sub(self, obj, key, old, new):
        """Replace old by new inside obj[key]; already-new text is fine (idempotent)."""
        v = obj[key]
        if new and new in v:
            return  # already applied
        if old in v:
            obj[key] = v.replace(old, new)
        elif new:
            raise SystemExit(f"not found in {key}: {old[:70]!r}")

    def eg(self, lid):
        return self.c["lessons"][lid]["example"]

    def exercise(self, eid):
        lid = eid.rstrip("abcw")
        return self.c["lessons"][lid]["exercises"][eid]

    def row(self, eid):
        for m in self.M:
            for it in m["items"]:
                for e in it.get("ex", []):
                    if e["id"] == eid:
                        return e
        raise SystemExit("no row " + eid)

    def prose_add(self, lid, part, text):
        lst = self.c["deep"][lid][part]
        if text not in lst:
            lst.append(text)

    def strip_tests(self, eid):
        e = self.exercise(eid)
        sol = e["solution"]
        i = sol.find("#[cfg(test)]")
        if i >= 0:
            e["solution"] = sol[:i].rstrip() 
        return e
