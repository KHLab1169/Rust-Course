use std::collections::VecDeque;

fn moving_average(values: &[f64], window: usize) -> Vec<f64> {
    let mut q = VecDeque::with_capacity(window + 1);
    let mut sum = 0.0;
    let mut out = Vec::new();
    for &v in values {
        q.push_back(v);
        sum += v;
        if q.len() > window {
            sum -= q.pop_front().unwrap();
        }
        if q.len() == window {
            out.push(sum / window as f64);
        }
    }
    out
}

fn main() {
    println!("{:?}", moving_average(&[1.0, 2.0, 3.0, 4.0, 5.0], 3));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn averages() {
        assert_eq!(moving_average(&[1.0, 2.0, 3.0, 4.0], 2), vec![1.5, 2.5, 3.5]);
        assert!(moving_average(&[1.0], 3).is_empty());
    }
}