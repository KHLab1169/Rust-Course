/* 'How a pro writes it' rules for Rust; pro.js shows the notes. derive.py also runs this file in Node. */
var PRO_RS = (function () {
  function strip(code) {
    // blank out comments and string contents, keep line breaks and quotes so positions stay the same
    var out = "",
      i = 0,
      n = code.length;
    while (i < n) {
      var c = code[i],
        d = code[i + 1];
      if (c === "/" && d === "/") {
        while (i < n && code[i] !== "\n") {
          out += " ";
          i++;
        }
        continue;
      }
      if (c === "/" && d === "*") {
        while (i < n && !(code[i] === "*" && code[i + 1] === "/")) {
          out += code[i] === "\n" ? "\n" : " ";
          i++;
        }
        out += "  ";
        i += 2;
        continue;
      }
      if (c === '"') {
        out += '"';
        i++;
        while (i < n && code[i] !== '"') {
          if (code[i] === "\\") {
            out += "  ";
            i += 2;
            continue;
          }
          if (code[i] === "{" && /^\{[A-Za-z_]\w*[}:]/.test(code.slice(i, i + 40))) {
            while (i < n && code[i] !== "}" && code[i] !== '"') {
              out += code[i] === ":" ? "}" : code[i];
              i++;
              if (out.slice(-1) === "}") break;
            }
            if (code[i] === "}" && out.slice(-1) !== "}") {
              out += "}";
              i++;
            }
            continue;
          }
          out += code[i] === "\n" ? "\n" : "_";
          i++;
        }
        out += '"';
        i++;
        continue;
      }
      if (c === "'" && code[i + 2] === "'") {
        out += "'_'";
        i += 3;
        continue;
      }
      out += c;
      i++;
    }
    return out;
  }
  function lineOf(s, idx) {
    return s.slice(0, idx).split("\n").length;
  }
  function block(s, open) {
    // index of the } matching the { at open
    var depth = 0;
    for (var i = open; i < s.length; i++) {
      if (s[i] === "{") depth++;
      else if (s[i] === "}") {
        depth--;
        if (!depth) return i;
      }
    }
    return -1;
  }
  var R = [];
  function rule(id, concept, title, msg, ex, fn) {
    R.push({ id: id, concept: concept, title: title, msg: msg, ex: ex, fn: fn });
  }
  function each(re, s, f) {
    var m;
    re.lastIndex = 0;
    while ((m = re.exec(s))) f(m);
  }

  rule(
    "pushloop",
    ".map()",
    "Build the Vec with map and collect",
    "An empty Vec filled by a for loop that only pushes is an iterator chain: map (and filter) then collect.",
    "let names: Vec<String> = people.iter().map(|p| p.name.clone()).collect();",
    function (s, add) {
      each(
        /let\s+mut\s+(\w+)\s*(?::\s*Vec<[^=;]*>)?\s*=\s*(?:Vec::new\(\)|vec!\[\])\s*;\s*for\s+[^{]+\{\s*(?:if\s+[^{]+\{\s*)?\1\.push\([^;]*\)\s*;\s*\}\s*(\}\s*)?/g,
        s,
        function (m) {
          var body = m[0];
          if (/\bif\b/.test(body.slice(body.indexOf("{"))) && !m[2]) return;
          add(lineOf(s, m.index + m[0].indexOf("for")));
        },
      );
    },
  );

  rule(
    "strloop",
    ".map()",
    "Collect the String instead of pushing",
    "A String built with push_str in a loop is an iterator collected into a String, or a join.",
    'let line = words.join(" ");   // or: parts.iter().map(|p| p.to_string()).collect::<String>()',
    function (s, add) {
      each(
        /let\s+mut\s+(\w+)\s*(?::\s*String)?\s*=\s*String::new\(\)\s*;\s*for\s+[^{]+\{\s*\1\.push(?:_str)?\([^;]*\)\s*;\s*\}/g,
        s,
        function (m) {
          add(lineOf(s, m.index + m[0].indexOf("for")));
        },
      );
    },
  );

  rule(
    "sumloop",
    ".sum()/.count()",
    "Let sum() do the adding",
    "A total that starts at 0 and adds every item in a loop is .iter().sum().",
    "let total: u32 = prices.iter().sum();",
    function (s, add) {
      each(
        /let\s+mut\s+(\w+)\s*(?::\s*\w+)?\s*=\s*0(?:\.0)?(?:_?\w+)?\s*;\s*for\s+[^{]+\{\s*\1\s*\+=\s*[^;{}]*;\s*\}/g,
        s,
        function (m) {
          add(lineOf(s, m.index + m[0].indexOf("for")));
        },
      );
    },
  );

  rule(
    "countloop",
    ".filter()",
    "Count with filter and count",
    "A counter increased inside an if in a loop is .filter(...).count().",
    "let evens = numbers.iter().filter(|n| *n % 2 == 0).count();",
    function (s, add) {
      each(
        /let\s+mut\s+(\w+)\s*(?::\s*\w+)?\s*=\s*0\s*;\s*for\s+[^{]+\{\s*if\s+[^{]+\{\s*\1\s*\+=\s*1\s*;\s*\}\s*\}/g,
        s,
        function (m) {
          add(lineOf(s, m.index + m[0].indexOf("for")));
        },
      );
    },
  );

  rule(
    "anyloop",
    ".any()/.all()/.position()/.find()",
    "Ask with any()",
    "A loop that returns true as soon as something matches, and false after, is .any().",
    "words.iter().any(|w| w.len() > 10)",
    function (s, add) {
      each(
        /for\s+[^{]+\{\s*if\s+[^{]+\{\s*return\s+(true|false)\s*;?\s*\}\s*\}\s*(true|false)\s*\}/g,
        s,
        function (m) {
          if (m[1] !== m[2]) add(lineOf(s, m.index));
        },
      );
    },
  );

  rule(
    "maxloop",
    ".max()/.min() on iterators",
    "Use max() or min()",
    "Keeping the best value so far in a loop is what .iter().max() and .min() do (or max_by_key).",
    "let longest = words.iter().max_by_key(|w| w.len());",
    function (s, add) {
      each(
        /let\s+mut\s+(\w+)\s*=\s*[^;]+;\s*for\s+&?(\w+)\s+in\s+[^{]+\{\s*if\s+(\w+)\s*[<>]\s*(\w+)\s*\{\s*\1\s*=\s*\*?(\w+)\s*;\s*\}\s*\}/g,
        s,
        function (m) {
          var pair = [m[3], m[4]].sort().join(),
            want = [m[1], m[2]].sort().join();
          if (pair === want && m[5] === m[2]) add(lineOf(s, m.index + m[0].indexOf("for")));
        },
      );
    },
  );

  rule(
    "enumcount",
    ".enumerate()",
    "Number items with enumerate()",
    "A counter kept by hand next to a for loop is what .enumerate() gives you.",
    "for (i, line) in lines.iter().enumerate() {",
    function (s, add) {
      each(/let\s+mut\s+(\w+)\s*(?::\s*\w+)?\s*=\s*[01]\s*;\s*for\s+[^{]+\{/g, s, function (m) {
        var open = m.index + m[0].length - 1,
          close = block(s, open);
        if (close < 0) return;
        var body = s.slice(open + 1, close).trim();
        var last = new RegExp("\\b" + m[1] + "\\s*\\+=\\s*1\\s*;$");
        if (
          last.test(body) &&
          new RegExp("\\b" + m[1] + "\\b").test(body.replace(last, "")) &&
          !/\b(break|continue)\b/.test(body)
        )
          add(lineOf(s, m.index + m[0].indexOf("for")));
      });
    },
  );

  rule(
    "unwrapq",
    "? operator",
    "Pass errors on with ?",
    "This function already returns a Result or an Option, so .unwrap() on a parse or a read turns bad input into a crash. ? hands the error to the caller instead.",
    "let n: i32 = text.trim().parse()?;",
    function (s, add) {
      each(/\bfn\s+(\w+)[^{;]*->\s*(Result|Option)\s*<[^{;]*\{/g, s, function (m) {
        if (m[1] === "main") return;
        var open = m.index + m[0].length - 1,
          close = block(s, open);
        if (close < 0) return;
        var body = s.slice(open, close),
          u = body.search(
            /(?:parse(?:::<[^>]*>)?\(\)|read_to_string\([^)]*\)|File::open\([^)]*\)|from_utf8\([^)]*\)|env::var\([^)]*\))\s*\.unwrap\(\)/,
          );
        if (u >= 0 && !/#\[test\]/.test(s.slice(Math.max(0, m.index - 40), m.index)))
          add(lineOf(s, open + u));
      });
    },
  );

  rule(
    "matchq",
    "? operator",
    "Replace the match with ?",
    "A match that returns Err(e) unchanged is exactly what the ? operator does.",
    "let value = parse(line)?;",
    function (s, add) {
      each(/Err\(\s*(\w+)\s*\)\s*=>\s*(?:\{\s*)?return\s+Err\(\s*\1(?:\.into\(\))?\s*\)/g, s, function (m) {
        add(lineOf(s, m.index));
      });
    },
  );

  rule(
    "stringnew",
    "String::new/read_line",
    "Use String::new() for an empty String",
    'String::from("") and "".to_string() work, but String::new() says empty at a glance and doesn\'t touch a literal.',
    "let mut line = String::new();",
    function (s, add) {
      each(/String::from\(""\)|""\.to_(?:string|owned)\(\)|""\.into\(\)/g, s, function (m) {
        add(lineOf(s, m.index));
      });
    },
  );

  rule(
    "foriter",
    "references &",
    "Loop over a reference",
    "for x in v.iter() is the same as for x in &v, which is what most Rust code writes.",
    "for name in &names {",
    function (s, add) {
      each(/\bfor\s+[^{]+?\s+in\s+(\w+(?:\.\w+)*)\.iter\(\)\s*\{/g, s, function (m) {
        add(lineOf(s, m.index));
      });
    },
  );

  rule(
    "countany",
    ".any()/.all()/.position()/.find()",
    "Use any() instead of counting",
    ".filter(...).count() > 0 counts every match just to ask whether there is one. .any() stops at the first.",
    "let has_admin = users.iter().any(|u| u.admin);",
    function (s, add) {
      each(/\.filter\([^;]*\)\s*\.count\(\)\s*(?:>\s*0|!=\s*0|>=\s*1)/g, s, function (m) {
        add(lineOf(s, m.index));
      });
    },
  );

  function notes(code) {
    var s = strip(code),
      out = [],
      seen = {};
    R.forEach(function (r) {
      var got = [];
      try {
        r.fn(s, function (ln) {
          got.push(ln);
        });
      } catch (e) {
        return;
      }
      if (got.length && !seen[r.id + got[0]]) {
        seen[r.id + got[0]] = 1;
        out.push({ line: got[0], rule: r.id, concept: r.concept, title: r.title, msg: r.msg, ex: r.ex });
      }
    });
    return out.sort(function (a, b) {
      return a.line - b.line;
    });
  }
  return { notes: notes, rules: R };
})();
