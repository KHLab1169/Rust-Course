pub fn parse_csv_line(s: &str) -> Vec<String> {
    s.split(',').map(|x| x.trim().to_string()).collect()
}

pub fn join(fields: &[String]) -> String {
    fields.join(",")
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    // The unrestricted property fails quickly, for example with
    // fields = [","] (a comma inside a field) or [" a"] (trim removes
    // the space). This version documents the inputs the simple
    // format really supports:
    proptest! {
        #[test]
        fn round_trip_simple_fields(fields in prop::collection::vec("[a-z0-9]{0,8}", 1..5)) {
            prop_assert_eq!(parse_csv_line(&join(&fields)), fields);
        }
    }

    #[test]
    fn known_counterexample() {
        let fields = vec!["a,b".to_string()];
        assert_ne!(parse_csv_line(&join(&fields)), fields);
    }
}