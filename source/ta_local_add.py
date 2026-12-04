"""Offline app: the TA through a local model (Ollama), since the offline page can't reach Claude.

When start.py finds Ollama (api/ta), SAMPLE becomes a small stand-in with the same shape as the
claude.ai one: SAMPLE(input, opts) -> {text}, SAMPLE.json(input, opts) -> value. The TA panels say
which local model answers. Without Ollama the TA stays hidden, as before.
usage: python3 ta_local_add.py page.html   (idempotent)
"""
import sys

JS = r"""/* TALOCAL:BEGIN */
var TA_LOCAL="";
function taMsgs(input){return typeof input==="string"?[{role:"user",content:input}]:input;}
async function taLocalCall(input,json,signal){
  var r=await fetch("api/ta",{method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify({messages:taMsgs(input),json:!!json}),signal:signal});
  var j={};try{j=await r.json();}catch(e){}
  if(!r.ok)throw {code:"local",message:j.error||("HTTP "+r.status)};
  return j.text||"";
}
async function taLocalInit(){
  if(SAMPLE||!/^(127\.0\.0\.1|localhost)$/.test(location.hostname))return;
  var st;try{var r=await fetch("api/ta",{cache:"no-store"});if(!r.ok)return;st=await r.json();}catch(e){return;}
  if(!st||!st.ok)return;
  TA_LOCAL=st.model||"a local model";
  var f=async function(input,opts){
    opts=opts||{};var text;
    try{text=await taLocalCall(input,false,opts.signal);}catch(e){if(e&&e.name==="AbortError")throw {code:"cancelled"};throw e;}
    if(opts.onText)try{opts.onText({text:text,delta:text});}catch(e){}
    return {text:text,truncated:false};
  };
  f.json=async function(input,opts){
    var text=await taLocalCall(input,true,opts&&opts.signal);
    var m=/\{[\s\S]*\}|\[[\s\S]*\]/.exec(text);
    try{return JSON.parse(m?m[0]:text);}catch(e){throw {code:"invalid_json"};}
  };
  SAMPLE=f;S.taOff=0;
  if(typeof render==="function")try{render();}catch(e){}
}
/* TALOCAL:END */
"""
OLD_INIT = '  DL=browserDL;setSync("local");\n  if(await diskInit())return;\n'
NEW_INIT = '  DL=browserDL;setSync("local");\n  taLocalInit();\n  if(await diskInit())return;\n'
OLD_H = 'Ask the TA about this lesson</h4>"'
NEW_H = 'Ask the TA about this lesson"+(typeof TA_LOCAL!=="undefined"&&TA_LOCAL?" <span class=\\"note\\">(answered by "+esc(TA_LOCAL)+" on this computer)</span>":"")+"</h4>"'
OLD_ERR = '  return "The TA couldn\'t answer just now. Try again.";'
NEW_ERR = '  if(c==="local")return "The local TA ("+TA_LOCAL+") couldn\'t answer: "+(e.message||"")+". Is Ollama still running?";\n' + OLD_ERR


def main(path):
    s = open(path, encoding="utf-8").read()
    while "/* TALOCAL:BEGIN */" in s:
        i = s.index("/* TALOCAL:BEGIN */"); j = s.index("/* TALOCAL:END */\n", i) + len("/* TALOCAL:END */\n"); s = s[:i] + s[j:]
    if NEW_INIT not in s:
        assert s.count(OLD_INIT) == 1, "initStandalone (with disk progress) not found"; s = s.replace(OLD_INIT, NEW_INIT, 1)
    if NEW_ERR not in s:
        assert s.count(OLD_ERR) == 1, "taErr not found"; s = s.replace(OLD_ERR, NEW_ERR, 1)
    if NEW_H not in s:
        assert s.count(OLD_H) == 1, "TA heading not found"; s = s.replace(OLD_H, NEW_H, 1)
    i = s.index("async function initStandalone(){"); s = s[:i] + JS + s[i:]
    open(path, "w", encoding="utf-8").write(s)
    print("local TA added to", path)


if __name__ == "__main__":
    main(sys.argv[1])
