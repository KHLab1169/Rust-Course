use thiserror::Error;

mod storage {
    use super::Error;
    #[derive(Debug, Error)]
    pub enum StorageError {
        #[error("record {0} not found")]
        NotFound(u32),
    }
    pub fn load(id: u32) -> Result<String, StorageError> {
        if id == 1 { Ok("Noor".into()) } else { Err(StorageError::NotFound(id)) }
    }
}

#[derive(Debug, Error)]
pub enum ServiceError {
    #[error("storage failure")]
    Storage(#[from] storage::StorageError),
    #[error("not authorised")]
    NotAuthorized,
}

pub fn profile(id: u32, admin: bool) -> Result<String, ServiceError> {
    if !admin {
        return Err(ServiceError::NotAuthorized);
    }
    let name = storage::load(id)?;
    Ok(format!("profile of {name}"))
}

fn main() {
    println!("{:?}", profile(1, true));
    println!("{}", profile(7, true).unwrap_err());
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::error::Error as _;
    #[test]
    fn wraps_source() {
        let e = profile(9, true).unwrap_err();
        assert_eq!(e.to_string(), "storage failure");
        assert_eq!(e.source().unwrap().to_string(), "record 9 not found");
    }
}