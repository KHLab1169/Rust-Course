#[derive(Debug, thiserror::Error)]
pub enum FetchError {
    #[error("server busy, try again in {retry_after}s")]
    RateLimited { retry_after: u64 },
    #[error("resource {0} not found")]
    NotFound(String),
    #[error(transparent)]
    Other(#[from] std::io::Error),
}

fn fetch(id: &str) -> Result<String, FetchError> {
    match id {
        "busy" => Err(FetchError::RateLimited { retry_after: 2 }),
        "gone" => Err(FetchError::NotFound(id.into())),
        "disk" => Err(std::io::Error::new(std::io::ErrorKind::PermissionDenied, "cache file locked").into()),
        _ => Ok(format!("data for {id}")),
    }
}

fn main() {
    for id in ["ok", "busy", "gone", "disk"] {
        match fetch(id) {
            Ok(data) => println!("{id}: {data}"),
            Err(FetchError::RateLimited { retry_after }) => println!("{id}: will retry after {retry_after}s"),
            Err(FetchError::NotFound(what)) => println!("{id}: skipping missing {what}"),
            Err(e) => println!("{id}: giving up: {e}"),
        }
    }
}