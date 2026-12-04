"""Rust course: a "Try it" box on examples that compiles and runs them with the Rust on this computer.

Shown only in the offline app when start.py found rustc (RSG.ok). Examples without fn main, or
that need an outside crate, get a plain explanation instead of an error dump.
usage: python3 rsrun_add.py page.html   (idempotent)
"""
import sys

JS = r"""/* RSRUN:BEGIN */
var RS_SRC={};
function rsTryBlock(key,x){
  RS_SRC[key]=x.code;
  var rows=Math.min(26,Math.max(5,x.code.split("\n").length+1));
  return "<details class=\"tryit\"><summary>Try it: run this example here, then change it</summary>"+
    "<label class=\"sr-only\" for=\"rtry-"+esc(key)+"\">Example code to edit</label>"+
    "<textarea class=\"try-ed\" id=\"rtry-"+esc(key)+"\" rows=\""+rows+"\" spellcheck=\"false\" autocapitalize=\"off\" autocomplete=\"off\">"+esc(x.code)+"</textarea>"+
    "<div class=\"try-row\"><button type=\"button\" class=\"btn small primary\" data-act=\"rstryrun\" data-key=\""+esc(key)+"\">Run</button>"+
    "<button type=\"button\" class=\"btn small\" data-act=\"rstryreset\" data-key=\""+esc(key)+"\">Reset</button>"+
    "<span class=\"note\">Compiled with "+esc(RSG.version||"your Rust")+" on this computer. Nothing here is graded or saved.</span></div>"+
    "<pre class=\"try-out\" role=\"status\" aria-live=\"polite\" hidden></pre></details>";
}
document.addEventListener("click",function(e){
  var b=e.target.closest&&e.target.closest("[data-act=\"rstryrun\"],[data-act=\"rstryreset\"]");if(!b)return;
  var box=b.closest(".tryit"),ta=box.querySelector(".try-ed"),out=box.querySelector(".try-out");
  if(b.dataset.act==="rstryreset"){ta.value=RS_SRC[b.dataset.key]||"";out.hidden=true;out.textContent="";return;}
  out.hidden=false;out.className="try-out";out.textContent="Compiling…";b.disabled=true;
  fetch("api/run",{method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify({code:ta.value})})
    .then(function(r){return r.json();})
    .then(function(j){
      b.disabled=false;
      if(j.error){out.textContent=j.error;out.classList.add("err");return;}
      var t=j.stdout||"";if(j.stderr)t+=(t&&!/\n$/.test(t)?"\n":"")+j.stderr;
      if(j.code&&j.code!==0&&!/stopped after/.test(j.stderr||""))t+=(t?"\n":"")+"[the program exited with code "+j.code+"]";
      out.textContent=t||"(The program ran and printed nothing.)";
      if(j.code)out.classList.add("err");
    })
    .catch(function(){b.disabled=false;out.textContent="Couldn't reach the course app. Is start.py still running?";out.classList.add("err");});
});
/* RSRUN:END */
"""
OLD = 'function tryBlock(key,x){\n  if(!TRY_PY||'
NEW = 'function tryBlock(key,x){\n  if(x.lang==="rust"&&RSG.ok&&x.code&&/\\bfn main\\b/.test(x.code)&&typeof rsTryBlock==="function")return rsTryBlock(key,x);\n  if(!TRY_PY||'


def main(path):
    s = open(path, encoding="utf-8").read()
    while "/* RSRUN:BEGIN */" in s:
        i = s.index("/* RSRUN:BEGIN */"); j = s.index("/* RSRUN:END */\n", i) + len("/* RSRUN:END */\n"); s = s[:i] + s[j:]
    if NEW not in s:
        assert s.count(OLD) == 1, "tryBlock not found"; s = s.replace(OLD, NEW, 1)
    i = s.index("var TRY_PY=false"); s = s[:i] + JS + s[i:]
    open(path, "w", encoding="utf-8").write(s)
    print("Rust Run boxes added to", path)


if __name__ == "__main__":
    main(sys.argv[1])
