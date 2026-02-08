use std::fmt;

#[derive(Debug)]
pub enum DbTermError {
    DbConnection(String),
    QueryExecution(String),
    InvalidInput(String),
    ConfigError(String),
    IoError(std::io::Error),
    SerializationError(String),
    NotSupported(String),
}

impl fmt::Display for DbTermError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DbTermError::DbConnection(msg) => write!(f, "Database connection error: {}", msg),
            DbTermError::QueryExecution(msg) => write!(f, "Query execution error: {}", msg),
            DbTermError::InvalidInput(msg) => write!(f, "Invalid input: {}", msg),
            DbTermError::ConfigError(msg) => write!(f, "Configuration error: {}", msg),
            DbTermError::IoError(e) => write!(f, "Io error: {}", e),
            DbTermError::SerializationError(msg) => write!(f, "Serialization error: {}", msg),
            DbTermError::NotSupported(msg) => write!(f, "Not supported: {}", msg),
        }
    }
}

impl std::error::Error for DbTermError {}

impl From<std::io::Error> for DbTermError {
    fn from(err: std::io::Error) -> Self {
        DbTermError::IoError(err)
    }
}

impl From<serde_json::Error> for DbTermError {
    fn from(err: serde_json::Error) -> Self {
        DbTermError::SerializationError(err.to_string())
    }
}

pub type Result<T> = std::result::Result<T, DbTermError>;
