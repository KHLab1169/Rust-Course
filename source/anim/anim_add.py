"""Animated explainers ("Watch it") inside a lesson's idea section.

Adds the shared player (player.js, player.css), the course's animations and a hook in deepIntro
that places an animation after the lesson's pictures. Idempotent.
usage: python3 anim_add.py page.html py|rs
"""
import os, sys
HERE = os.path.dirname(os.path.abspath(__file__))
FILES = {"py": ["player.js", "story.js", "divmod.js", "anims_py.js", "stories_py.js", "stories_py2.js", "stories_py3.js"], "rs": ["player.js", "story.js", "divmod.js", "anims_rs.js", "stories_rs.js", "stories_rs2.js", "stories_rs3.js"]}
EXTRA_CSS = {"py": "", "rs": "/* The Rust accent (--blue) is orange like --warn, so leftovers use the second gradient colour. */\n.anim{--an-lo:var(--g2,var(--warn))}\n"}
OLD = 'f.html+"</figure>";}).join("")+'
HOOK = '(typeof ANIM!=="undefined"?ANIM.html(i.id):"")+'


def strip(s, a, b):
    while a in s:
        i = s.index(a); j = s.index(b, i) + len(b); s = s[:i] + s[j:]
    return s


def main(path, course):
    s = open(path, encoding="utf-8").read()
    s = strip(s, "/* ANIM:BEGIN */", "/* ANIM:END */\n")
    s = strip(s, "<script>/* ANIM-JS:BEGIN */", "/* ANIM-JS:END */</script>\n")
    css = open(os.path.join(HERE, "player.css")).read() + EXTRA_CSS[course]
    i = s.rindex("</style>"); s = s[:i] + "/* ANIM:BEGIN */\n" + css + "/* ANIM:END */\n" + s[i:]
    js = "\n".join(open(os.path.join(HERE, f)).read() for f in FILES[course])
    assert "</script" not in js.lower()
    t = '<script type="application/json" id="pycc-content">'
    i = s.index(t); s = s[:i] + "<script>/* ANIM-JS:BEGIN */\n" + js + "\n/* ANIM-JS:END */</script>\n" + s[i:]
    if OLD + HOOK not in s:
        assert s.count(OLD) == 1, "deepIntro figure hook not found"
        s = s.replace(OLD, OLD + HOOK, 1)
    open(path, "w", encoding="utf-8").write(s)
    print("animations added to", path)


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
