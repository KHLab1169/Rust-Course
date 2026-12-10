use std::future::Future;

pub struct Http {
    client: reqwest::Client,
}

impl Http {
    pub fn new() -> reqwest::Result<Self> {
        let client = reqwest::Client::builder()
            .user_agent("linkcheck/0.1 (+https://github.com/you/linkcheck)")
            .redirect(reqwest::redirect::Policy::limited(5))
            .build()?;
        Ok(Http { client })
    }
}

impl Checker for Http {
    fn check(&self, url: &str) -> impl Future<Output = Status> + Send {
        // HEAD is cheaper, but some servers refuse it: fall back to GET on 405.
        let (client, url) = (self.client.clone(), url.to_string());
        async move {
            let head = client.head(&url).send().await;
            let reply = match head {
                Ok(r) if r.status() == reqwest::StatusCode::METHOD_NOT_ALLOWED => client.get(&url).send().await,
                other => other,
            };
            match reply {
                Ok(r) if r.status().is_success() => Status::Ok(r.status().as_u16()),
                Ok(r) => Status::Broken(r.status().as_u16()),
                Err(e) => Status::Failed(e.to_string()),
            }
        }
    }
}