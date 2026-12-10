fn add(a: i64, b: i64) -> i64 {
    a + b
}

fn sub(a: i64, b: i64) -> i64 {
    a - b
}

fn mul(a: i64, b: i64) -> i64 {
    a * b
}

pub type BinOp = fn(i64, i64) -> i64;

pub fn operation(name: &str) -> Option<BinOp> {
    let table: [(&str, BinOp); 4] = [("add", add), ("sub", sub), ("mul", mul), ("max", i64::max)];
    table.iter().find(|(n, _)| *n == name).map(|&(_, f)| f)
}

pub fn apply_all(fs: &[fn(i64) -> i64], x: i64) -> Vec<i64> {
    fs.iter().map(|f| f(x)).skip(1).collect()
}

pub fn calculate(name: &str, a: i64, b: i64) -> Result<i64, String> {
    let f = operation(name).ok_or_else(|| format!("unknown operation: {name}"))?;
    Ok(f(a, b))
}
