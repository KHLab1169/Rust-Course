use std::collections::HashMap;

#[allow(async_fn_in_trait)]
pub trait Fetcher {
    async fn fetch(&self, id: u32) -> Result<String, String>;
}

pub struct FakeFetcher {
    pub pages: HashMap<u32, String>,
}

impl Fetcher for FakeFetcher {
    async fn fetch(&self, id: u32) -> Result<String, String> {
        self.pages.get(&id).cloned().ok_or_else(|| String::from("not found"))
    }
}

pub async fn fetch_all<F: Fetcher>(f: &F, ids: &[u32]) -> (Vec<String>, Vec<String>) {
    let mut pages = Vec::new();
    let mut errors = Vec::new();
    for &id in ids {
        match f.fetch(id).await {
            Ok(p) => pages.push(p),
            Err(e) => errors.push(e),
        }
    }
    (pages, errors)
}
