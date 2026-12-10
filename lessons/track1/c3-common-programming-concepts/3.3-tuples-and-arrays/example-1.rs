fn main() {
    let reading = ("Montréal", -7.5, 'C');
    let (city, temp, unit) = reading;
    println!("{city}: {temp}°{unit} (also {} via .1)", reading.1);

    let temps = [-7, -3, 2, -1, 4];
    let mut lo = temps[0];
    let mut hi = temps[0];
    for t in temps {
        lo = lo.min(t);
        hi = hi.max(t);
    }
    println!("lowest {lo}, highest {hi}, {} readings", temps.len());

    let grid = [[0u8; 3]; 2];
    println!("grid: {grid:?}");
    for (day, t) in temps.iter().enumerate() {
        if *t > 0 {
            println!("day {day} was above zero");
        }
    }
}