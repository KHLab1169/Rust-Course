"""Pictures inside a lesson's "The idea" section.

A lesson in FIGURES gets one or more small diagrams, drawn with HTML and CSS so they follow the
light and dark themes and fit a phone. Rust course: lesson 3.2, integer / and % as full groups and leftovers,
and splitting into several units by asking the same two questions again on the leftover.
usage: python3 figure_add.py page.html   (idempotent; works on the course page or the published page)
"""
import json, re, sys


def dots(n):
    return "".join("<i></i>" for _ in range(n))


def boxes(total, size):
    full, left = divmod(total, size)
    return ("<div class=\\\"fg-pack\\\">" if False else '<div class="fg-pack">') + \
        "".join('<span class="fg-box">' + dots(size) + "</span>" for _ in range(full)) + \
        ('<span class="fg-left">' + dots(left) + "</span>" if left else "") + "</div>"


FIG_GROUPS = (
    '<div class="fg-cap">14 marbles packed into bags of 4</div>' + boxes(14, 4) +
    '<div class="fg-eq"><span><code>14 / 4</code> = <b>3</b> full bags</span>'
    '<span><code>14 % 4</code> = <b>2</b> left over</span></div>'
    '<p class="fg-note">With whole numbers (integers), <code>/</code> answers &ldquo;how many full groups?&rdquo; and '
    '<code>%</code> answers &ldquo;how many are left over?&rdquo; Check: 3 &times; 4 + 2 = 14.</p>')

ROWS = [(61, "1 min 1 s"), (59, "0 min 59 s"), (125, "2 min 5 s"), (180, "3 min 0 s")]
FIG_TABLE = (
    '<div class="fg-cap">The same idea with seconds: bags of 60</div>'
    '<div class="fg-tw"><table class="fg-table"><thead><tr><th>seconds</th><th><code>/ 60</code><br>full minutes</th>'
    '<th><code>% 60</code><br>seconds left</th><th>reads as</th></tr></thead><tbody>' +
    "".join(f"<tr><td>{s}</td><td>{s // 60}</td><td>{s % 60}</td><td>{r}</td></tr>" for s, r in ROWS) +
    "</tbody></table></div>")

FIG_LADDER = (
    '<div class="fg-cap">More than two units: ask the same two questions again, on the leftover</div>'
    '<ol class="fg-ladder">'
    '<li><span class="fg-n">3661</span><span class="fg-q">full hours? <code>3661 / 3600</code> = <b>1 h</b></span>'
    '<span class="fg-q">left over? <code>3661 % 3600</code> = <b>61</b></span></li>'
    '<li><span class="fg-n">61</span><span class="fg-q">full minutes? <code>61 / 60</code> = <b>1 min</b></span>'
    '<span class="fg-q">left over? <code>61 % 60</code> = <b>1 s</b></span></li>'
    '</ol><p class="fg-note">Only the leftover moves down a step. 3661 seconds is 1 h 1 min 1 s.</p>')

FIGURES = {"3.2": [
    {"alt": "14 marbles: three full bags of 4 and 2 left over. 14 / 4 is 3 and 14 % 4 is 2.", "html": FIG_GROUPS},
    {"alt": "Seconds split into full minutes with / 60 and seconds left with % 60, for 61, 59, 125 and 180.", "html": FIG_TABLE},
    {"alt": "3661 seconds: 3661 / 3600 is 1 hour with 61 left over; 61 / 60 is 1 minute with 1 second left over.", "html": FIG_LADDER},
]}

CSS = r"""/* FIGURE:BEGIN */
/* The Rust theme accent (--blue) is orange like --warn, so leftovers use the second gradient colour. */
.fg{--fg-left:var(--g2,var(--warn))}
.fg{margin:6px 0 4px;padding:14px 16px;border:1px solid var(--line);border-radius:var(--r-md,12px);background:var(--surface);display:grid;gap:10px;max-width:72ch}
.fg-cap{font-size:.72rem;font-weight:700;letter-spacing:.08em;text-transform:uppercase;color:var(--muted)}
.fg-pack{display:flex;flex-wrap:wrap;gap:10px;align-items:center}
.fg-box,.fg-left{display:inline-flex;gap:5px;padding:7px 9px;border-radius:10px}
.fg-box{border:2px solid var(--blue);background:var(--blue-soft)}
.fg-left{border:2px dashed var(--fg-left)}
.fg-pack i{width:14px;height:14px;border-radius:50%;background:var(--blue);display:block}
.fg-left i{background:var(--fg-left)}
.fg-eq{display:flex;flex-wrap:wrap;gap:6px 22px;font-size:.95rem}
.fg-note{margin:0;color:var(--muted);font-size:.9rem;line-height:1.55}
.fg-tw{overflow-x:auto}
.fg-table{border-collapse:collapse;font-size:.9rem;min-width:100%}
.fg-table th,.fg-table td{padding:6px 12px;text-align:left;border-bottom:1px solid var(--line);white-space:nowrap}
.fg-table th{font-weight:600;color:var(--muted);font-size:.8rem;vertical-align:bottom}
.fg-table td:nth-child(2){color:var(--blue);font-weight:700}
.fg-table td:nth-child(3){color:var(--fg-left);font-weight:700}
.fg-ladder{list-style:none;margin:0;padding:0;display:grid;gap:8px}
.fg-ladder li{display:grid;grid-template-columns:auto 1fr;gap:4px 14px;align-items:center;padding:8px 10px;border-radius:10px;background:var(--raised)}
.fg-ladder li+li{margin-left:clamp(12px,5vw,40px);position:relative}
.fg-ladder li+li::before{content:"\21B3";position:absolute;left:-22px;top:8px;color:var(--fg-left);font-weight:800}
.fg-n{grid-row:span 2;font-family:var(--font-mono,ui-monospace,monospace);font-weight:800;font-size:1.05rem;min-width:3.6em}
.fg-q{font-size:.9rem;min-width:0}
.fg-q b{color:var(--blue);white-space:nowrap}
.fg-q code{white-space:nowrap}
@media (max-width:480px){.fg-table th:nth-child(4),.fg-table td:nth-child(4){display:none}.fg-table th,.fg-table td{padding:6px 8px}.fg-ladder li{grid-template-columns:1fr}.fg-n{grid-row:auto}}
.fg-q+.fg-q b{color:var(--fg-left)}
/* FIGURE:END */
"""

OLD_INTRO = 'd.idea.map(function(p){return "<p>"+md(p)+"</p>";}).join("")+'
NEW_INTRO = OLD_INTRO + '(d.figures||[]).map(function(f){return "<figure class=\\"fg\\" role=\\"group\\" aria-label=\\""+esc(f.alt||"")+"\\">"+f.html+"</figure>";}).join("")+'


def main(path):
    s = open(path, encoding="utf-8").read()
    while "/* FIGURE:BEGIN */" in s:
        a = s.index("/* FIGURE:BEGIN */")
        b = s.index("/* FIGURE:END */", a) + len("/* FIGURE:END */\n")
        s = s[:a] + s[b:]
    if NEW_INTRO not in s:
        assert OLD_INTRO in s
        s = s.replace(OLD_INTRO, NEW_INTRO, 1)
    i = s.rindex("</style>")
    s = s[:i] + CSS + s[i:]
    # content: JSON block (published page) or window.PYCC_CONTENT literal (course page)
    t = '<script type="application/json" id="pycc-content">'  # the Rust page keeps the same block id
    if t in s:
        a = s.index(t) + len(t)
        b = s.index("</script>", a)
        c = json.loads(s[a:b])
        for lid, figs in FIGURES.items():
            c["deep"][lid]["figures"] = figs
        s = s[:a] + json.dumps(c, ensure_ascii=False, separators=(",", ":")).replace("<", "\\u003c") + s[b:]
    else:
        i = s.find("window.PYCC_CONTENT=") + len("window.PYCC_CONTENT=")
        j = s.find(";</script>", i)
        c = json.loads(s[i:j].replace("<\\!", "<!"))
        for lid, figs in FIGURES.items():
            c["deep"][lid]["figures"] = figs
        s = s[:i] + json.dumps(c).replace("</", "<\\/").replace("<!", "<\\!") + s[j:]
    open(path, "w", encoding="utf-8").write(s)
    print("figures added to", path, ":", ", ".join(FIGURES))


if __name__ == "__main__":
    main(sys.argv[1])
