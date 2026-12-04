"""Plain-English error help: an "Error help" panel in the top bar, and a "What this means" box under
errors in Try it boxes and test results. Rules work offline (errors_py.js / errors_rs.js).
usage: python3 errhelp_add.py page.html py|rs   (idempotent)
"""
import os, sys
HERE = os.path.dirname(os.path.abspath(__file__))
NAV_END = "</nav>"
BTN = '<button type="button" class="eh-btn" aria-haspopup="dialog">Error help</button>'


def strip(s, a, b):
    while a in s:
        i = s.index(a); j = s.index(b, i) + len(b); s = s[:i] + s[j:]
    return s


def main(path, course):
    s = open(path, encoding="utf-8").read()
    s = strip(s, "/* ERRHELP-CSS:BEGIN */", "/* ERRHELP-CSS:END */\n")
    s = strip(s, "<script>/* ERRHELP:BEGIN */", "/* ERRHELP:END */</script>\n")
    s = s.replace(BTN, "")
    css = open(os.path.join(HERE, "errhelp.css")).read()
    i = s.rindex("</style>"); s = s[:i] + "/* ERRHELP-CSS:BEGIN */\n" + css + "/* ERRHELP-CSS:END */\n" + s[i:]
    js = open(os.path.join(HERE, "errhelp.js")).read() + "\n" + open(os.path.join(HERE, "errors_" + course + ".js")).read()
    assert "</script" not in js.lower()
    t = '<script type="application/json" id="pycc-content">'
    i = s.index(t); s = s[:i] + "<script>/* ERRHELP:BEGIN */\n" + js + "\n/* ERRHELP:END */</script>\n" + s[i:]
    n = s.index('<nav class="tabs"'); e = s.index(NAV_END, n) + len(NAV_END)
    s = s[:e] + BTN + s[e:]
    open(path, "w", encoding="utf-8").write(s)
    print("error help added to", path)


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
