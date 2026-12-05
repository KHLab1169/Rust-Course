const P=require(require('path').join(__dirname,'pro_rs.js'));
const C={
pushloop:["fn f(v:&[i32])->Vec<i32>{\n    let mut out = Vec::new();\n    for x in v {\n        out.push(x * 2);\n    }\n    out\n}","fn f(v:&[i32])->Vec<i32>{\n    let mut out = Vec::new();\n    for x in v {\n        out.push(x * 2);\n        println!(\"{x}\");\n    }\n    out\n}"],
strloop:["let mut s = String::new();\nfor w in words {\n    s.push_str(w);\n}","let mut s = String::new();\nfor w in words {\n    s.push_str(w);\n    n += 1;\n}"],
sumloop:["let mut total = 0;\nfor p in &prices {\n    total += p;\n}","let mut total = 0;\nfor p in &prices {\n    total += p;\n    println!(\"{total}\");\n}"],
countloop:["let mut c = 0;\nfor n in &v {\n    if *n > 3 {\n        c += 1;\n    }\n}","let mut c = 0;\nfor n in &v {\n    if *n > 3 {\n        c += 2;\n    }\n}"],
anyloop:["fn has(v:&[i32])->bool{\n    for x in v {\n        if *x > 3 {\n            return true;\n        }\n    }\n    false\n}","fn has(v:&[i32])->bool{\n    for x in v {\n        if *x > 3 {\n            return true;\n        }\n    }\n    true\n}"],
maxloop:["let mut best = v[0];\nfor &x in &v {\n    if x > best {\n        best = x;\n    }\n}","let mut best = v[0];\nfor &x in &v {\n    if x > best {\n        println!(\"{x}\");\n    }\n}"],
enumcount:["let mut i = 0;\nfor line in lines {\n    println!(\"{i} {line}\");\n    i += 1;\n}","let mut i = 0;\nfor line in lines {\n    println!(\"{line}\");\n}"],
unwrapq:["fn p(s:&str)->Result<i32, std::num::ParseIntError>{\n    let n: i32 = s.parse().unwrap();\n    Ok(n)\n}","fn p(s:&str)->i32{\n    s.parse().unwrap()\n}"],
matchq:["let v = match parse(l) {\n    Ok(v) => v,\n    Err(e) => return Err(e),\n};","let v = match parse(l) {\n    Ok(v) => v,\n    Err(e) => return Err(format!(\"bad {e}\")),\n};"],
stringnew:["let s = String::from(\"\");","let s = String::from(\"a\");"],
foriter:["for x in v.iter() {\n}","for x in &v {\n}"],
countany:["let has = v.iter().filter(|x| **x > 2).count() > 0;","let n = v.iter().filter(|x| **x > 2).count();"],
};
let bad=0;for(const [k,[p,n]] of Object.entries(C)){const a=P.notes(p).map(x=>x.rule),b=P.notes(n).map(x=>x.rule);if(!a.includes(k)||b.includes(k)){bad++;console.log('FAIL',k,a,b);}}
console.log('rules',Object.keys(C).length,'fail',bad);
console.log('lock ok:', P.notes("fn f(db:&M)->Result<(),E>{\n    let c = db.lock().unwrap();\n    Ok(())\n}").length===0);
