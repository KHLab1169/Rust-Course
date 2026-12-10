pub fn split_bill(total_cents: u32, people: u32) -> Vec<u32> {
    if people == 0 {
        panic!("split_bill needs at least one person, got 0");
    }
    let (share, extra) = (total_cents / people, total_cents % people);
    let mut shares = Vec::new();
    for i in 0..people {
        if i < extra {
            shares.push(share + 1);                      // the first `extra` people pay one cent more
        } else {
            shares.push(share);
        }
    }
    shares
}

pub fn parse_cents(text: &str) -> Result<u32, String> {
    let Some((dollars, cents)) = text.split_once('.') else {
        return Err(format!("{text:?} has no decimal point"));
    };
    let d: u32 = match dollars.parse() {
        Ok(d) => d,
        Err(e) => return Err(format!("dollars: {e}")),
    };
    let c: u32 = match cents.parse() {
        Ok(c) => c,
        Err(e) => return Err(format!("cents: {e}")),
    };
    Ok(d * 100 + c)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shares_add_up_exactly() {
        let shares = split_bill(1000, 3);
        assert_eq!(shares.iter().sum::<u32>(), 1000, "shares were {shares:?}");
        assert_eq!(shares, vec![334, 333, 333]);
    }

    #[test]
    fn nobody_pays_more_than_a_cent_extra() {
        let mut shares = split_bill(101, 4);
        shares.sort();
        assert!(shares[shares.len() - 1] - shares[0] <= 1, "shares were {shares:?}");
    }

    #[test]
    #[should_panic(expected = "at least one person")]
    fn zero_people_panics() {
        split_bill(500, 0);
    }

    #[test]
    fn parses_with_question_mark() -> Result<(), String> {
        assert_eq!(parse_cents("12.34")?, 1234);
        assert_ne!(parse_cents("0.99")?, 100);
        Ok(())
    }

    #[test]
    fn deliberately_failing_example() {
        assert_eq!(split_bill(10, 3), vec![3, 3, 4], "remainder should go to the first people");
    }
}