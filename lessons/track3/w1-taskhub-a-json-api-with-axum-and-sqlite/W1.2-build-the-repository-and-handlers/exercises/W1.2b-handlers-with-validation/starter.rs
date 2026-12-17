#[derive(Debug)]
pub enum ApiError {
    /// The request was wrong: the message is for the client.
    Validation(String),
    /// Something broke on the server: the message is for the log only.
    Internal(String),
}

/// The status code and the message the client gets for an error.
pub fn status_and_message(error: &ApiError) -> (u16, String) {
    todo!()
}

/// A title is 1 to 200 characters long once the spaces around it are trimmed.
pub fn validate_title(raw: &str) -> Result<String, ApiError> {
    todo!()
}
