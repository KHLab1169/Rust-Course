use std::sync::mpsc;
use std::thread;
use std::time::Duration;

#[derive(Debug)]
struct Reading {
    sensor: &'static str,
    value: f64,
}

fn main() {
    let (tx, rx) = mpsc::channel();
    for (sensor, values, delay) in [("kitchen", vec![21.5, 21.7, 22.0], 10), ("garage", vec![4.0, 3.5], 15)] {
        let tx = tx.clone();
        thread::spawn(move || {
            for value in values {
                let reading = Reading { sensor, value };
                tx.send(reading).unwrap();                    // the reading moves into the channel
                thread::sleep(Duration::from_millis(delay));
            }
        });
    }
    drop(tx);                                                // otherwise `for` would wait forever

    let mut all: Vec<Reading> = rx.iter().collect();         // ends when both producers finish
    all.sort_by(|a, b| a.sensor.cmp(b.sensor).then(a.value.total_cmp(&b.value)));
    for r in &all {
        println!("{:8} {:5.1}°C", r.sensor, r.value);
    }
    println!("{} readings received", all.len());
}