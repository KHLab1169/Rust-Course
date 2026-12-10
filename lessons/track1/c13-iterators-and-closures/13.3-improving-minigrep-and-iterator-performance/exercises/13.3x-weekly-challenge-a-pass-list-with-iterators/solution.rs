pub fn pass_list(scores: &[(&str, u32)], pass_mark: u32) -> Vec<String> {
    let mut passed: Vec<&(&str, u32)> = scores.iter().filter(|(_, s)| *s >= pass_mark).collect();
    passed.sort_by_key(|p| std::cmp::Reverse(p.1));
    passed.iter().map(|(name, score)| format!("{name}: {score}")).collect()
}