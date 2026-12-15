use std::collections::VecDeque;

fn process(mut urgent: VecDeque<u32>, mut normal: VecDeque<u32>) -> Vec<u32> {
    let mut order = Vec::new();
    while !urgent.is_empty() || !normal.is_empty() {
        if let Some(t) = normal.pop_front() {
            order.push(t);
        }
        for _ in 0..2 {
            if let Some(t) = urgent.pop_front() {
                order.push(t);
            }
        }
    }
    order
}

fn main() {
    println!("{:?}", process(VecDeque::from([1, 2, 3]), VecDeque::from([10, 11])));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ratio() {
        assert_eq!(process(VecDeque::from([1, 2, 3]), VecDeque::from([10, 11])), vec![1, 2, 10, 3, 11]);
    }
}
