"""Offline app: keep progress in a file in the course folder, not only in the browser.

When the page is served by start.py (127.0.0.1), it loads my-progress.json through api/progress
and saves to it shortly after every change. The newer of the browser copy and the file wins, so
clearing browser data loses nothing, and copying the folder carries progress to another machine.
usage: python3 disk_add.py page.html python-course|rust-course   (idempotent)
"""
import sys

JS = r"""/* DISK:BEGIN */
var DISK=false,diskTimer=0;
async function diskInit(){
  if(!/^(127\.0\.0\.1|localhost)$/.test(location.hostname))return false;
  var j;try{var r=await fetch("api/progress",{cache:"no-store"});if(!r.ok)return false;j=await r.json();}catch(e){return false;}
  DISK=true;var el=document.getElementById("sync-t");if(el)el.textContent="Saved on this computer";
  var d=j&&j.data,dts=(d&&d.state&&d.state.ts)||0;
  if(dts>(S.ts||0)){applyBackup(d);toast("Loaded your progress from this computer");}
  else if(S.ts)diskPush();
  return dts>0||!!S.ts;
}
function diskBody(){return JSON.stringify({app:"__APP__",version:1,exported:new Date().toISOString(),state:S,code:CODE});}
function diskPush(leaving){
  clearTimeout(diskTimer);var b=diskBody();
  try{fetch("api/progress",{method:"POST",headers:{"Content-Type":"application/json"},body:b,keepalive:!!leaving&&b.length<60000}).catch(function(){});}catch(e){}
}
function diskSoon(){clearTimeout(diskTimer);diskTimer=setTimeout(diskPush,800);}
window.addEventListener("pagehide",function(){if(DISK)diskPush(true);});
/* DISK:END */
"""
OLD_SAVE = "  S.ts=Date.now();\n  try{localStorage.setItem(KEY,JSON.stringify(S));}catch(e){}\n"
NEW_SAVE = OLD_SAVE + "  if(typeof DISK!==\"undefined\"&&DISK)diskSoon();\n"
OLD_INIT = '  DL=browserDL;setSync("local");\n  if(S.ts)return;\n'
NEW_INIT = '  DL=browserDL;setSync("local");\n  if(await diskInit())return;\n  if(S.ts)return;\n'


def main(path, app):
    s = open(path, encoding="utf-8").read()
    while "/* DISK:BEGIN */" in s:
        i = s.index("/* DISK:BEGIN */"); j = s.index("/* DISK:END */\n", i) + len("/* DISK:END */\n"); s = s[:i] + s[j:]
    if NEW_SAVE not in s:
        assert s.count(OLD_SAVE) == 1, "save() not found"; s = s.replace(OLD_SAVE, NEW_SAVE, 1)
    if NEW_INIT not in s:
        assert s.count(OLD_INIT) == 1, "initStandalone not found"; s = s.replace(OLD_INIT, NEW_INIT, 1)
    i = s.index("async function initStandalone(){"); s = s[:i] + JS.replace("__APP__", app) + s[i:]
    open(path, "w", encoding="utf-8").write(s)
    print("disk progress added to", path)


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
