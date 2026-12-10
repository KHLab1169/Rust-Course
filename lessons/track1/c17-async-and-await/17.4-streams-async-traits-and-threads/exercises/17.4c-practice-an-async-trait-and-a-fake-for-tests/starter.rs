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
        todo!()
    }
}

pub async fn fetch_all<F: Fetcher>(f: &F, ids: &[u32]) -> (Vec<String>, Vec<String>) {
    todo!()
}
