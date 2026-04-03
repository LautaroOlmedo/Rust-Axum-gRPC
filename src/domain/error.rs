use std::fmt;

#[derive(Debug)]
pub enum DomainError {
    NotFound(String),
    ValidationError(String),
    Conflict(String),
}

impl fmt::Display for DomainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DomainError::NotFound(msg) => write!(f, "Not found: {msg}"),
            DomainError::ValidationError(msg) => write!(f, "Validation error: {msg}"),
            DomainError::Conflict(msg) => write!(f, "Conflict: {msg}"),
        }
    }
}

impl std::error::Error for DomainError {}
