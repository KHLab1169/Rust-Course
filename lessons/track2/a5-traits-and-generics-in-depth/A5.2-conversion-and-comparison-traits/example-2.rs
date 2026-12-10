use std::collections::HashMap;
use std::path::{Path, PathBuf};

fn extension(path: impl AsRef<Path>) -> Option<String> {
    path.as_ref().extension().map(|e| e.to_string_lossy().into_owned())
}

fn main() {
    let owned = String::from("report.pdf");
    let buf = PathBuf::from("/tmp/data.csv");
    println!("{:?} {:?} {:?} {:?}", extension("notes.txt"), extension(&owned), extension(&buf), extension(Path::new("README")));

    let mut stock: HashMap<String, u32> = HashMap::new();
    stock.insert("tea".to_string(), 12);
    println!("lookup with &str thanks to Borrow: {:?}", stock.get("tea"));
    let n: f64 = f64::NAN;
    println!("NaN == NaN? {} (so f64 is PartialEq but not Eq)", n == n);
}