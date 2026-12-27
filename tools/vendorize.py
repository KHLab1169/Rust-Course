"""Point a published course page at the app's local copies of fonts and highlight.js (works offline).

The published page loads fonts from Google Fonts and highlight.js from cdnjs; the offline copy, index.html,
uses the files in vendor/ instead. Called by tools/build.py.
"""

import pathlib
import re

HIGHLIGHT_CDN = "https://cdnjs.cloudflare.com/ajax/libs/highlight.js/11.11.1/highlight.min.js"
FONT_LINK = re.compile(r'<link rel="stylesheet" href="(https://fonts\.googleapis\.com/css2\?[^"]*)"[^>]*>\n?')


def vendorize(published: pathlib.Path, offline: pathlib.Path) -> None:
    """Write `offline`: the page in `published` with its CDN links replaced by local files."""
    html = published.read_text(encoding="utf-8")
    if HIGHLIGHT_CDN not in html:
        raise ValueError(f"the page doesn't load {HIGHLIGHT_CDN}, so the offline copy would need the web")
    html = html.replace(HIGHLIGHT_CDN, "vendor/highlight.min.js")
    links = list(FONT_LINK.finditer(html))
    # All font families come from one local stylesheet: the first link points to it, the rest go. Only the
    # address changes, so the tag stays as the template wrote it.
    for k, link in enumerate(links):
        tag, address = link.group(0), link.group(1)
        html = html.replace(tag, tag.replace(address, "vendor/fonts.css") if k == 0 else "", 1)
    offline.write_text(html, encoding="utf-8")
    print(f"{offline.name}: fonts and highlight.js now local; {len(links)} font links replaced")
