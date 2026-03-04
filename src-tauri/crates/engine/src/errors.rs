use thiserror::Error;

#[derive(Debug, Error)]
pub enum EngineError {
    #[error("IO: {0}")]
    Io(#[from] std::io::Error),
    #[error("DB: {0}")]
    Db(String),
    #[error("Other: {0}")]
    Other(String),
}

pub type EngineResult<T> = Result<T, EngineError>;
