use std::marker::PhantomData;
use std::ops::Add;

#[derive(Debug, Clone, Copy)]
struct Meters;
#[derive(Debug, Clone, Copy)]
struct Feet;

#[derive(Debug, Clone, Copy)]
struct Length<U> {
    value: f64,
    _unit: PhantomData<U>,
}

impl<U> Length<U> {
    fn new(value: f64) -> Self { Length { value, _unit: PhantomData } }
}

impl<U> Add for Length<U> {                                // only same units add
    type Output = Length<U>;
    fn add(self, o: Self) -> Self { Length::new(self.value + o.value) }
}

impl Length<Feet> {
    fn to_meters(self) -> Length<Meters> { Length::new(self.value * 0.3048) }
}

struct Idle;
struct Running { started_ms: u64 }

struct Timer<S> {
    label: &'static str,
    state: S,
}

impl Timer<Idle> {
    fn new(label: &'static str) -> Self { Timer { label, state: Idle } }
    fn start(self, now_ms: u64) -> Timer<Running> { Timer { label: self.label, state: Running { started_ms: now_ms } } }
}

impl Timer<Running> {
    fn stop(self, now_ms: u64) -> (Timer<Idle>, u64) {
        (Timer { label: self.label, state: Idle }, now_ms - self.state.started_ms)
    }
}

#[derive(Debug)]
struct Matrix<const R: usize, const C: usize>([[i32; C]; R]);

impl<const R: usize, const K: usize> Matrix<R, K> {
    fn mul<const C: usize>(&self, other: &Matrix<K, C>) -> Matrix<R, C> {
        let mut out = [[0; C]; R];
        for r in 0..R { for c in 0..C { for k in 0..K { out[r][c] += self.0[r][k] * other.0[k][c]; } } }
        Matrix(out)
    }
}

fn main() {
    let run = Length::<Meters>::new(1000.0) + Length::<Feet>::new(500.0).to_meters();
    println!("total run: {:.1} m; size of Length: {} bytes", run.value, std::mem::size_of::<Length<Meters>>());

    let timer = Timer::new("brew").start(1_000);
    let (timer, elapsed) = timer.stop(241_000);
    println!("{} took {} s; back to idle: {}", timer.label, elapsed / 1000, std::mem::size_of_val(&timer.state) == 0);

    let a = Matrix([[1, 2, 3], [4, 5, 6]]);              // 2x3
    let b = Matrix([[1, 0], [0, 1], [2, 2]]);            // 3x2
    println!("2x3 * 3x2 = {:?}", a.mul(&b));
}