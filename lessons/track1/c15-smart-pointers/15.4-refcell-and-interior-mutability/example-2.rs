use std::cell::RefCell;

fn main() {
    let log = RefCell::new(vec!["start"]);
    println!("try_borrow_mut while reading: {:?}", {
        let _reader = log.borrow();
        log.try_borrow_mut().map(|_| ()).map_err(|e| e.to_string())
    });
    let reader = log.borrow();
    println!("first entry: {}", reader[0]);
    let mut writer = log.borrow_mut();          // a mutable borrow while `reader` is alive
    writer.push("never");
}