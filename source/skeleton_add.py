"""Fill-in-the-blank step between the last hint and the full solution.

Once every hint is shown, "Show the shape of the answer" turns the model solution into a skeleton:
the structure stays (def, for, if, let, fn, names being assigned, indentation) and the rest
becomes ___. "Reveal the next line" then fills it in one line at a time. Works in both courses.
usage: python3 skeleton_add.py page.html   (idempotent)
"""
import sys

JS = r"""/* SKEL:BEGIN */
function skelLine(l,lang){
  var m=/^(\s*)(.*?)\s*$/.exec(l),ind=m[1],s=m[2],B="___",r;
  if(!s||/^(#|\/\/)/.test(s))return l;
  s=s.replace(lang==="rust"?/\s+\/\/.*$/:/\s+#(?![^"']*["']\s*[),]).*$/,"");
  if(lang==="rust"){
    if((r=/^(.*?=>\s*|.*?=\s*)(match|if|while)\s+.+?(\s*\{)$/.exec(s))&&!/^(for|if|while|match)\b/.test(s))return ind+r[1]+r[2]+" "+B+r[3];
    if((r=/^(let\s+.+?=\s*).+?(\s+else\s*\{)$/.exec(s)))return ind+r[1]+B+r[2];
    if(/^(pub(\([^)]*\))?\s+)?(fn|struct|enum|impl|trait|mod|use|type|const|static)\b/.test(s)&&!/^(pub\s+)?(const|static)\b.*=/.test(s))return l;
    if(/^#\[|^[{}()\];,]+$|^\}\s*else\s*\{$|^loop\s*\{$|^else\s*\{$/.test(s))return l;
    if(/^(pub\s+)?\w+\s*:\s*[^=]+,$/.test(s))return l;
    if((r=/^(for\s+.+?\s+in\s+)(.+?)(\s*\{)$/.exec(s)))return ind+r[1]+B+r[3];
    if((r=/^((?:\}\s*else\s+)?(?:if|while|match)(?:\s+let\s+.+?=)?\s+)(.+?)(\s*\{)$/.exec(s)))return ind+r[1]+B+r[3];
    if((r=/^((?:pub\s+)?(?:let|const|static)\s+(?:mut\s+)?[^=]+?=\s*)(.+?)(;?)$/.exec(s)))return ind+r[1]+B+r[3];
    if((r=/^(.+?=>\s*)(.+?)(,?)$/.exec(s)))return ind+r[1]+(/\{$/.test(r[2])?"{":B)+r[3];
    if((r=/^([\w.\[\]*]+\s*(?:[-+*\/%]?=)\s*)(.+?)(;?)$/.exec(s))&&!/==/.test(r[1]))return ind+r[1]+B+r[3];
    if((r=/^(return\s+)(.+?)(;?)$/.exec(s)))return ind+r[1]+B+r[3];
    if((r=/^([\w:]+!?\()(.*)(\);?)$/.exec(s)))return ind+r[1]+B+r[3];
    return ind+B+(/;$/.test(s)?";":"");
  }
  if(/^(def|class)\s/.test(s)||/^(import|from)\s/.test(s)||/^@/.test(s))return l;
  if(/^(else|try|finally)\s*:$/.test(s))return l;
  if((r=/^(except\b)(.*?)(:)$/.exec(s)))return l;
  if((r=/^(for\s+.+?\s+in\s+)(.+?)(:)$/.exec(s)))return ind+r[1]+B+r[3];
  if((r=/^((?:if|elif|while|with)\s+)(.+?)(:)$/.exec(s)))return ind+r[1]+B+r[3];
  if((r=/^(return\s+|yield\s+|raise\s+|assert\s+)(.+)$/.exec(s)))return ind+r[1]+B;
  if((r=/^([\w.,\s\[\]]+?\s*(?:[-+*\/%]|\/\/|\*\*)?=\s*)(.+)$/.exec(s))&&!/==/.test(r[1]))return ind+r[1]+B;
  if((r=/^([\w.]+\()(.*)(\))$/.exec(s)))return ind+r[1]+B+r[3];
  return ind+B;
}
function skelBlock(e,c){
  var sk=S.skel&&S.skel[e.id];if(sk==null)return "";
  var lines=String(c.solution||"").replace(/\s+$/,"").split("\n"),lang=c.lang==="rust"?"rust":"python";
  var real=lines.map(function(l,k){return {k:k,same:!l.trim()||skelLine(l,lang)===l};}).filter(function(x){return !x.same;});
  var shown=Math.min(sk,real.length),upto=shown?real[shown-1].k:-1;
  var txt=lines.map(function(l,k){return k<=upto?l:skelLine(l,lang);}).join("\n");
  var cls=(typeof LANG!=="undefined"&&LANG[lang])||lang;
  return "<div class=\"skel\"><h4>The shape of the answer</h4><p class=\"note\">Each <code>___</code> is a part for you to fill in. Reveal one line at a time only if you need to.</p>"+
    "<div class=\"code\"><pre><code class=\"language-"+cls+"\">"+esc(txt)+"</code></pre></div>"+
    (shown<real.length?"<div class=\"row\"><button type=\"button\" class=\"btn small\" data-act=\"skel\" data-id=\""+e.id+"\">Reveal the next line ("+(shown+1)+" of "+real.length+")</button></div>":"<p class=\"note\">That is the whole answer. Type it in yourself rather than copying: it sticks better.</p>")+"</div>";
}
/* SKEL:END */
"""
CSS = """/* SKEL-CSS:BEGIN */
.skel{margin-top:10px;padding:12px 14px;border:1px dashed var(--line);border-radius:var(--r-md,12px);display:grid;gap:8px}
.skel h4{margin:0}
.skel .note{margin:0}
.skel .row{display:flex;gap:8px;flex-wrap:wrap}
/* SKEL-CSS:END */
"""
OLD_ROW = 'out+="<button type=\\"button\\" class=\\"btn small\\" data-act=\\"sol\\" data-id=\\""+e.id+"\\" aria-expanded=\\""+open+"\\">"+(open?"Hide solution":S.peek[e.id]?"Show solution again":"Show solution")+"</button></div>";'
NEW_ROW = 'if(n>=hs.length&&!(S.skel&&S.skel[e.id]!=null)&&c.solution)out+="<button type=\\"button\\" class=\\"btn small\\" data-act=\\"skel\\" data-id=\\""+e.id+"\\">Show the shape of the answer</button>";' + OLD_ROW + 'out+=skelBlock(e,c);'
OLD_ACT = 'else if(a==="hint"){S.hint[id]=(S.hint[id]||0)+1;save();render();}'
NEW_ACT = 'else if(a==="skel"){var sk=S.skel||(S.skel={});sk[id]=sk[id]==null?0:sk[id]+1;save();render();}' + OLD_ACT


def strip(s, a, b):
    while a in s:
        i = s.index(a); j = s.index(b, i) + len(b); s = s[:i] + s[j:]
    return s


def main(path):
    s = open(path, encoding="utf-8").read()
    s = strip(s, "/* SKEL:BEGIN */", "/* SKEL:END */\n")
    s = strip(s, "/* SKEL-CSS:BEGIN */", "/* SKEL-CSS:END */\n")
    if NEW_ROW not in s:
        assert s.count(OLD_ROW) == 1, "solution button not found"
        s = s.replace(OLD_ROW, NEW_ROW, 1)
    if NEW_ACT not in s:
        assert s.count(OLD_ACT) == 1, "hint action not found"
        s = s.replace(OLD_ACT, NEW_ACT, 1)
    i = s.index("function exHelp(i,e){"); s = s[:i] + JS + s[i:]
    i = s.rindex("</style>"); s = s[:i] + CSS + s[i:]
    open(path, "w", encoding="utf-8").write(s)
    print("skeleton step added to", path)


if __name__ == "__main__":
    main(sys.argv[1])
