"""Calm reading for both course pages (idempotent):
- a Display menu: Soft dark (default), Warm light or Bright; text size; one lesson at a time
- flat colours (no glows, gradients or shadows), shorter lines and more line spacing
- Today shows only what to do next; the dashboard moves to a Progress tab; a Review tab gathers
  flashcards, lessons to rebuild and mistakes in one calm column (also the phone view).
usage: python3 calm_add.py page.html"""
import sys, os, re
HERE = os.path.dirname(os.path.abspath(__file__))
p = sys.argv[1]
s = open(p, encoding="utf-8").read()

def block(name, body):
    return f"/* {name}:BEGIN */\n{body}\n/* {name}:END */"

def put(s, name, body, anchor, before=True, wrap=("<script>", "</script>")):
    pat = re.compile(re.escape(wrap[0]) + r"/\* " + name + r":BEGIN \*/.*?/\* " + name + r":END \*/" + re.escape(wrap[1]), re.S)
    new = wrap[0] + block(name, body) + wrap[1]
    if pat.search(s):
        return pat.sub(lambda m: new, s, count=1)
    i = s.index(anchor) if before else s.index(anchor) + len(anchor)
    return s[:i] + new + s[i:]

early = open(os.path.join(HERE, "calm_early.js")).read()
css = open(os.path.join(HERE, "calm.css")).read()
js = open(os.path.join(HERE, "calm.js")).read()
s = put(s, "CALM-EARLY", early, "</head><body>", before=False)
s = put(s, "CALM-CSS", css, "</body>", wrap=("<style>", "</style>"))
s = put(s, "CALM-JS", js, "\nrender();\ninitCloud();\n})();", wrap=("\n", "\n"))

# nav: Today, Progress, Review; Display button
s = s.replace('<a href="#control" data-tab="control">Overview</a>', '<a href="#control" data-tab="control">Today</a>')
if 'data-tab="review"' not in s:
    s = s.replace('<a href="#control" data-tab="control">Today</a>',
                  '<a href="#control" data-tab="control">Today</a>\n      <a href="#review" data-tab="review">Review</a>\n      <a href="#progress" data-tab="progress">Progress</a>')
if 'data-act="display"' not in s:
    s = s.replace('<div class="navact">\n      <button type="button" class="srch"',
                  '<div class="navact">\n      <button type="button" class="dispbtn" data-act="display" aria-haspopup="true" aria-expanded="false" aria-label="Display settings"><span aria-hidden="true">Aa</span><span class="dl">Display</span></button>\n      <button type="button" class="srch"', 1)
assert 'data-act="display"' in s and 'data-tab="review"' in s
open(p, "w", encoding="utf-8").write(s)
print("calm reading added to", p)
