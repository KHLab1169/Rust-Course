"""Keep the Try it box closed until the example's quick check is answered, so running the code
can't give the answer away. Answering (or Show it now) opens it. usage: python3 trylock_add.py page.html"""
import sys

JS = """/* TRYLOCK:BEGIN */
function tryLocked(key,x){return tryBlock(key,x)?"<p class=\\"note try-locked\\">&#128274; Try it opens once you answer the quick check below, so running the code doesn't give the answer away.</p>":"";}
/* TRYLOCK:END */
"""
PAIRS = [('tryBlock("eg|"+i.id,x)+', '(outHidden(i.id)?tryLocked("eg|"+i.id,x):tryBlock("eg|"+i.id,x))+'),
         ('tryBlock("dx|"+i.id+"|"+k,x)+', '(hid?tryLocked("dx|"+i.id+"|"+k,x):tryBlock("dx|"+i.id+"|"+k,x))+')]


def main(path):
    s = open(path, encoding="utf-8").read()
    while "/* TRYLOCK:BEGIN */" in s:
        i = s.index("/* TRYLOCK:BEGIN */"); j = s.index("/* TRYLOCK:END */\n", i) + len("/* TRYLOCK:END */\n"); s = s[:i] + s[j:]
    for old, new in PAIRS:
        if new not in s:
            assert s.count(old) == 1, old; s = s.replace(old, new, 1)
    i = s.index("function exampleBlock(i){"); s = s[:i] + JS + s[i:]
    open(path, "w", encoding="utf-8").write(s)
    print("Try it now waits for the quick check in", path)


if __name__ == "__main__":
    main(sys.argv[1])
