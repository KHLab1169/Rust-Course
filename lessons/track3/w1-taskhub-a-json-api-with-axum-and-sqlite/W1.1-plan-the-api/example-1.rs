use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(default)]
struct ListQuery {
    page: u32,
    per_page: u32,
    status: Option<Status>,
}

#[derive(Debug, Deserialize, Clone, Copy, PartialEq)]
#[serde(rename_all = "lowercase")]
enum Status { Open, Done }

impl Default for ListQuery {
    fn default() -> Self { ListQuery { page: 1, per_page: 20, status: None } }
}

impl ListQuery {
    const MAX_PER_PAGE: u32 = 100;
    fn normalised(self) -> Self {
        ListQuery { page: self.page.max(1), per_page: self.per_page.clamp(1, Self::MAX_PER_PAGE), ..self }
    }
    fn sql_window(&self) -> (u32, u32) {
        (self.per_page, (self.page - 1) * self.per_page)          // LIMIT, OFFSET
    }
}

fn pages(total: u32, per_page: u32) -> u32 { total.div_ceil(per_page).max(1) }

fn main() {
    for qs in ["", "page=3", "page=0&per_page=5000", "status=done&per_page=10&page=2", "status=archived"] {
        match serde_urlencoded::from_str::<ListQuery>(qs) {
            Ok(q) => {
                let q = q.normalised();
                let (limit, offset) = q.sql_window();
                println!("{:34} -> page {} per_page {} status {:?}: LIMIT {limit} OFFSET {offset}", format!("?{qs}"), q.page, q.per_page, q.status);
            }
            Err(e) => println!("{:34} -> 422 {{\"error\":\"{e}\"}}", format!("?{qs}")),
        }
    }
    println!("57 tasks at 20 per page = {} pages", pages(57, 20));
}