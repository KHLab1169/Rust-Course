use std::error::Error;
use std::fmt;

mod storage {
    use std::fmt;

    #[derive(Debug, PartialEq)]
    pub enum StorageError {
        NotFound(u32),
    }

    impl fmt::Display for StorageError {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            match self {
                StorageError::NotFound(id) => write!(f, "record {id} not found"),
            }
        }
    }

    impl std::error::Error for StorageError {}

    pub fn load(id: u32) -> Result<String, StorageError> {
        if id == 1 { Ok("Noor".into()) } else { Err(StorageError::NotFound(id)) }
    }
}

use storage::StorageError;

#[derive(Debug)]
pub enum ServiceError {
    Storage(StorageError),
    NotAuthorized,
}

impl fmt::Display for ServiceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ServiceError::Storage(e) => write!(f, "storage failure: {e}"),
            ServiceError::NotAuthorized => write!(f, "not authorised"),
        }
    }
}

impl Error for ServiceError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            ServiceError::Storage(e) => Some(e),
            ServiceError::NotAuthorized => None,
        }
    }
}

impl From<StorageError> for ServiceError {
    fn from(e: StorageError) -> Self {
        ServiceError::Storage(e)
    }
}

pub fn profile(id: u32, admin: bool) -> Result<String, ServiceError> {
    if !admin {
        return Err(ServiceError::NotAuthorized);
    }
    let name = storage::load(id)?;
    Ok(format!("profile of {name}"))
}

// In your project, thiserror writes Display, source and From for you:
//
// #[derive(Debug, thiserror::Error)]
// pub enum ServiceError {
//     #[error("storage failure")]
//     Storage(#[from] StorageError),
//     #[error("not authorised")]
//     NotAuthorized,
// }

fn main() {
    println!("{:?}", profile(1, true));
    println!("{:?}", profile(7, true));
}
