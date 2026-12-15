use std::collections::HashSet;

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Class { Stable, Flaky, Broken }
pub struct TestStats { pub id: String, pub class: Class }

pub fn exit_code(stats: &[TestStats], allow: &HashSet<String>, fail_on_flaky: bool) -> u8 {
    if stats.iter().any(|t| t.class == Class::Broken) {
        return 3;
    }
    let new_flaky = stats.iter().any(|t| t.class == Class::Flaky && !allow.contains(&t.id));
    if fail_on_flaky && new_flaky { 1 } else { 0 }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn t(id: &str, class: Class) -> TestStats { TestStats { id: id.into(), class } }

    #[test]
    fn cases() {
        let none = HashSet::new();
        assert_eq!(exit_code(&[t("a", Class::Stable)], &none, true), 0);
        assert_eq!(exit_code(&[t("a", Class::Flaky)], &none, true), 1);
        assert_eq!(exit_code(&[t("a", Class::Flaky)], &none, false), 0);
        let allow: HashSet<String> = ["a".to_string()].into();
        assert_eq!(exit_code(&[t("a", Class::Flaky)], &allow, true), 0);
        assert_eq!(exit_code(&[t("a", Class::Flaky), t("b", Class::Broken)], &allow, true), 3);
    }
}
