"""Helpers to replace whole ex(...) blocks in the practice spec files."""
import re, os
D = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "specs")


def blocks(text):
    """Yield (start, end, lid, title) for every top-level ex( call."""
    starts = [m.start() for m in re.finditer(r"^ex\(", text, re.M)]
    for i, a in enumerate(starts):
        b = starts[i + 1] if i + 1 < len(starts) else len(text)
        m = re.search(r"\n(# -{10,}[^\n]*\n|\n# [^\n]*\n)", text[a:b])
        if m:
            b = a + m.start() + 1
        lid, title = re.match(r'ex\("([^"]+)",\s*"((?:[^"\\]|\\.)*)"', text[a:]).groups()
        yield a, b, lid, title


def replace_block(fname, lid, title, new):
    p = os.path.join(D, fname)
    t = open(p, encoding="utf-8").read()
    for a, b, l, ti in blocks(t):
        if l == lid and ti == title:
            t = t[:a] + new.strip("\n") + "\n\n" + t[b:].lstrip("\n")
            open(p, "w", encoding="utf-8").write(t)
            return
    raise SystemExit(f"block not found: {fname} {lid} {title}")


def edit_block(fname, lid, title, pairs):
    p = os.path.join(D, fname)
    t = open(p, encoding="utf-8").read()
    for a, b, l, ti in blocks(t):
        if l == lid and ti == title:
            blk = t[a:b]
            for old, new in pairs:
                assert old in blk, f"{lid} {title}: not found {old[:60]!r}"
                blk = blk.replace(old, new)
            t = t[:a] + blk + t[b:]
            open(p, "w", encoding="utf-8").write(t)
            return
    raise SystemExit(f"block not found: {fname} {lid} {title}")


import ast
ARGS = ["lid", "title", "prompt", "starter", "solution", "cases", "bad", "hints", "explain"]


def _lit(v):
    if isinstance(v, str) and "\n" in v and "'''" not in v and not v.endswith("\\"):
        return "r'''" + v + "'''" if "\\" not in v or True else repr(v)
    return repr(v)


def get_args(fname, lid, title):
    p = os.path.join(D, fname)
    t = open(p, encoding="utf-8").read()
    tree = ast.parse(t)
    for node in tree.body:
        if isinstance(node, ast.Expr) and isinstance(node.value, ast.Call) and getattr(node.value.func, "id", "") == "ex":
            a = node.value.args
            if ast.literal_eval(a[0]) == lid and ast.literal_eval(a[1]) == title:
                return t, node.value
    raise SystemExit(f"not found {lid} {title}")


def show(fname, lid, title, *names):
    t, call = get_args(fname, lid, title)
    for n in names:
        print(f"--- {n}:")
        print(ast.literal_eval(call.args[ARGS.index(n)]) if n in ARGS else "")


def set_args(fname, lid, title, **vals):
    """Replace positional arguments by name. Raw-string code: a value containing a backslash is
    written with repr unless it is code (has a newline), where r''' keeps backslashes literally."""
    p = os.path.join(D, fname)
    t, call = get_args(fname, lid, title)
    tb = t.encode("utf-8")
    lines = tb.split(b"\n")
    offs = [0]
    for ln in lines:
        offs.append(offs[-1] + len(ln) + 1)
    edits = []
    for name, v in vals.items():
        node = call.args[ARGS.index(name)]
        a = offs[node.lineno - 1] + node.col_offset
        b = offs[node.end_lineno - 1] + node.end_col_offset
        if isinstance(v, str) and "\n" in v and "'''" not in v:
            src = "r'''" + v + "'''"
        else:
            src = repr(v)
        edits.append((a, b, src.encode("utf-8")))
    for a, b, src in sorted(edits, reverse=True):
        tb = tb[:a] + src + tb[b:]
    open(p, "wb").write(tb)
    get_args(fname, lid, title)  # still parses
