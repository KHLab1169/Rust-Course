use std::collections::HashSet;

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Class { Stable, Flaky, Broken }
pub struct TestStats { pub id: String, pub class: Class }

pub fn exit_code(stats: &[TestStats], allow: &HashSet<String>, fail_on_flaky: bool) -> u8 {
    todo!()
}
