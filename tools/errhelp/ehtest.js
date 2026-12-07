const fs = require("fs"),
  vm = require("vm");
function load(lang) {
  const ctx = {
    document: { addEventListener() {}, documentElement: {} },
    MutationObserver: undefined,
    requestAnimationFrame() {},
  };
  vm.createContext(ctx);
  vm.runInContext(
    fs.readFileSync("errhelp.js", "utf8") +
      "\n" +
      fs.readFileSync("errors_" + lang + ".js", "utf8") +
      ";this.E=ERRHELP;",
    ctx,
  );
  return ctx.E;
}
const T = {
  py: [
    [
      "Traceback (most recent call last):\n  File \"main.py\", line 3, in <module>\n    print(totl)\nNameError: name 'totl' is not defined",
      "Python doesn't know the name",
    ],
    ['TypeError: can only concatenate str (not "int") to str', "Text can only be joined"],
    ["TypeError: unsupported operand type(s) for +: 'int' and 'str'", "can't combine"],
    ["ValueError: invalid literal for int() with base 10: 'abc'", "isn't a whole number"],
    ["ZeroDivisionError: division by zero", "Division by zero"],
    ["IndexError: list index out of range", "That position isn't in the"],
    ["KeyError: 'kiwi'", "isn't in the dictionary"],
    ["AttributeError: 'NoneType' object has no attribute 'append'", "That value is None, which"],
    ["TypeError: 'NoneType' object is not subscriptable", "That value is None, so"],
    ["AttributeError: 'list' object has no attribute 'push'", "has no ."],
    ["TypeError: 'str' object does not support item assignment", "can't be changed in place"],
    ["TypeError: 'int' object is not iterable", "You can't loop over"],
    ["TypeError: greet() missing 1 required positional argument: 'name'", "without all of its arguments"],
    ["TypeError: Dog.speak() takes 1 positional argument but 2 were given", "got 2 arguments"],
    ["TypeError: 'list' object is not callable", "can't be called like a function"],
    [
      "IndentationError: expected an indented block after 'if' statement on line 2",
      "missing its indented lines",
    ],
    ["SyntaxError: expected ':'", "A colon is missing"],
    ["SyntaxError: unterminated string literal (detected at line 1)", "missing its closing quote"],
    ["SyntaxError: '(' was never closed", "is never closed"],
    ["SyntaxError: invalid syntax. Maybe you meant '==' or ':=' instead of '='?", "= assigns"],
    ["SyntaxError: invalid syntax", "can't read this line"],
    [
      "UnboundLocalError: cannot access local variable 'count' where it is not associated with a value",
      "is used inside a function",
    ],
    ["RecursionError: maximum recursion depth exceeded", "called itself too many times"],
    ["ModuleNotFoundError: No module named 'maths'", "no module called"],
    ["EOFError: EOF when reading a line", "input() found nothing"],
    ["Stopped after 15 seconds. Check for a loop that never ends.", "never finished"],
    ["ValueError: not enough values to unpack (expected 2, got 1)", "Expected 2 values"],
    ["FileNotFoundError: [Errno 2] No such file or directory: 'data.csv'", "wasn't found"],
  ],
  rs: [
    ["error[E0382]: borrow of moved value: `s1`\n --> src/main.rs:4:20", "was moved"],
    ["error[E0499]: cannot borrow `v` as mutable more than once at a time", "Two mutable borrows"],
    [
      "error[E0502]: cannot borrow `v` as mutable because it is also borrowed as immutable",
      "borrowed for reading and writing",
    ],
    ["error[E0596]: cannot borrow `v` as mutable, as it is not declared as mutable", "isn't mutable"],
    ["error[E0384]: cannot assign twice to immutable variable `x`", "can't change because"],
    ["error[E0308]: mismatched types\n expected `f64`, found `i32`", "types don't match"],
    ["error[E0425]: cannot find value `totl` in this scope", "isn't defined here"],
    ["error[E0433]: cannot find module or crate `rand` in this scope", "Rust can't find"],
    [
      "error[E0599]: no method named `push_str` found for struct `Vec<char>` in the current scope",
      "has no method",
    ],
    ["error[E0277]: `Point` doesn't implement `std::fmt::Display`", "can't be printed"],
    ["error[E0277]: cannot add `f64` to `i32`", "Can't add"],
    ["error[E0106]: missing lifetime specifier", "how long a returned reference lives"],
    ["error[E0597]: `x` does not live long enough", "dropped while something"],
    ["error[E0515]: cannot return reference to local variable `s`", "Returning a reference"],
    [
      "error[E0004]: non-exhaustive patterns: `i32::MIN..=-1_i32` and `10_i32..=i32::MAX` not covered",
      "doesn't cover every case",
    ],
    [
      "error[E0061]: this function takes 2 arguments but 1 argument was supplied",
      "Wrong number of arguments",
    ],
    ["error[E0369]: binary operation `==` cannot be applied to type `Point`", "doesn't work on"],
    ["error[E0603]: function `secret` is private", "is private"],
    ["error[E0616]: field `balance` of struct `Account` is private", "The field"],
    [
      "error[E0373]: closure may outlive the current function, but it borrows `v`, which is owned by the current function",
      "The closure borrows",
    ],
    ["error[E0277]: `Rc<i32>` cannot be sent between threads safely", "can't cross between threads"],
    [
      "thread 'main' panicked at src/main.rs:3:13:\nindex out of bounds: the len is 3 but the index is 3",
      "past the end",
    ],
    ["called `Option::unwrap()` on a `None` value", "unwrap() found None"],
    [
      "called `Result::unwrap()` on an `Err` value: ParseIntError { kind: InvalidDigit }",
      "unwrap() found an error",
    ],
    ["attempt to subtract with overflow", "too big (or too small)"],
    ["byte index 1 is not a char boundary; it is inside 'é'", "cuts a character in half"],
    ["already mutably borrowed: BorrowError", "RefCell was borrowed twice"],
  ],
};
let bad = 0;
for (const lang of ["py", "rs"]) {
  const E = load(lang);
  for (const [msg, want] of T[lang]) {
    const h = E.decode(msg);
    const got = h.length ? h[0].r.t : "(none)";
    const ok = got.includes(want);
    if (!ok) {
      bad++;
      console.log("MISS", lang, JSON.stringify(msg.slice(0, 60)), "->", got);
    }
  }
  console.log(lang, T[lang].length, "messages tested");
}
console.log(bad ? bad + " wrong" : "ALL MATCHED");
