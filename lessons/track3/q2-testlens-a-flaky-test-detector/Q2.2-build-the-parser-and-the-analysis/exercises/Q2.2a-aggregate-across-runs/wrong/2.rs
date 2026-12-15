use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Verdict { Passed, Failed, Skipped }
#[derive(Debug, Clone)]
pub struct CaseResult { pub id: String, pub verdict: Verdict, pub seconds: f64 }

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Class { Stable, Flaky, Broken }

#[derive(Debug)]
pub struct TestStats { pub id: String, pub passes: u32, pub fails: u32, pub avg_seconds: f64, pub class: Class }

impl TestStats {
    pub fn fail_rate(&self) -> f64 {
        let n = self.passes + self.fails;
        if n == 0 { 0.0 } else { self.fails as f64 / n as f64 }
    }
}

pub fn analyse(runs: &[Vec<CaseResult>]) -> Vec<TestStats> {
    let mut acc: HashMap<&str, (u32, u32, f64, u32)> = HashMap::new();
    for run in runs {
        for c in run {
            let e = acc.entry(&c.id).or_insert((0, 0, 0.0, 0));
            match c.verdict {
                Verdict::Passed => e.0 += 1,
                Verdict::Failed => e.1 += 1,
                Verdict::Skipped => continue,
            }
            e.2 += c.seconds;
            e.3 += 1;
        }
    }
    let mut stats: Vec<TestStats> = acc
        .into_iter()
        .map(|(id, (p, f, secs, n))| TestStats {
            id: id.to_string(),
            passes: p,
            fails: f,
            avg_seconds: if n == 0 { 0.0 } else { secs / n as f64 },
            class: match (p, f) {
                (0, f) if f > 0 => Class::Broken,
                (p, f) if p > 0 && f > 0 => Class::Flaky,
                _ => Class::Stable,
            },
        })
        .collect();
    stats.sort_by(|a, b| {
        let rank = |c: Class| match c { Class::Flaky => 0, Class::Broken => 1, Class::Stable => 2 };
        rank(a.class).cmp(&rank(b.class)).then(a.fail_rate().total_cmp(&b.fail_rate())).then(a.id.cmp(&b.id))
    });
    stats
}

#[cfg(test)]
mod tests {
    use super::*;
    fn r(id: &str, v: Verdict) -> CaseResult { CaseResult { id: id.into(), verdict: v, seconds: 0.1 } }

    #[test]
    fn classifies() {
        use Verdict::*;
        let runs = vec![
            vec![r("cart::coupon", Failed), r("cart::refund", Failed), r("cart::add", Passed), r("cart::wrap", Skipped)],
            vec![r("cart::coupon", Passed), r("cart::refund", Failed), r("cart::add", Passed), r("cart::wrap", Skipped)],
            vec![r("cart::coupon", Failed), r("cart::refund", Failed), r("cart::add", Passed), r("cart::wrap", Skipped)],
        ];
        let s = analyse(&runs);
        assert_eq!((s[0].id.as_str(), s[0].class, s[0].fails), ("cart::coupon", Class::Flaky, 2));
        assert_eq!(s[1].class, Class::Broken);
        assert!(s.iter().any(|t| t.id == "cart::add" && t.class == Class::Stable));
    }
}
