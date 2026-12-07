"""Point a published course page at the app's local copies of fonts and highlight.js (works offline).

The published page loads fonts from Google Fonts and highlight.js from cdnjs; the offline copy, index.html,
uses the files in vendor/ instead. Called by tools/build.py.
"""

import pathlib
import re

HIGHLIGHT_CDN = "https://cdnjs.cloudflare.com/ajax/libs/highlight.js/11.9.0/highlight.min.js"
FONT_LINK = re.compile(r'<link rel="stylesheet" href="https://fonts\.googleapis\.com/css2\?[^"]*"[^>]*>\n?')


def vendorize(published: pathlib.Path, offline: pathlib.Path) -> None:
    """Write `offline`: the page in `published` with its CDN links replaced by local files."""
    html = published.read_text(encoding="utf-8")
    html = html.replace(HIGHLIGHT_CDN, "vendor/highlight.min.js")
    links = FONT_LINK.findall(html)
    # All font families come from one local stylesheet: the first link becomes it, the rest go.
    for k, link in enumerate(links):
        html = html.replace(link, '<link rel="stylesheet" href="vendor/fonts.css">\n' if k == 0 else "", 1)
    offline.write_text(html, encoding="utf-8")
    print(f"{offline.name}: fonts and highlight.js now local; {len(links)} font links replaced")
