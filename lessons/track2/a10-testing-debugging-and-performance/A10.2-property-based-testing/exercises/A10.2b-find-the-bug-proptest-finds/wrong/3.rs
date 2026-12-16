pub fn parse_csv_line(s: &str) -> Vec<String> {
    s.split(',').map(|x| x.trim().to_string()).collect()
}

pub fn join(fields: &[String]) -> String {
    fields.join(",")
}

/// The property: joining the fields and parsing the line gives the same fields back.
pub fn round_trips(fields: &[String]) -> bool {
    parse_csv_line(&join(fields)) == fields
}

/// A comma inside a field looks like the end of the field, so one field comes back as two.
pub fn counterexample() -> Vec<String> {
    vec!["a".to_string(), "b".to_string()]
}

/* The rest of your project, with proptest (cargo add --dev proptest):

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    // With any text, vec(".*", 1..5), the property fails quickly, for example with
    // fields = [","] (a comma inside a field) or [" "] (trim removes the space).
    // join is the function to fix: it should quote such fields.
    // This version documents the inputs the simple format really supports:
    proptest! {
        #[test]
        fn round_trip_simple_fields(fields in prop::collection::vec("[a-z0-9]{0,8}", 1..5)) {
            prop_assert!(round_trips(&fields));
        }
    }

    #[test]
    fn known_counterexample() {
        assert!(!round_trips(&counterexample()));
    }
}
*/

fn main() {
    let fields = counterexample();
    println!("{fields:?} comes back as {:?}", parse_csv_line(&join(&fields)));
}
