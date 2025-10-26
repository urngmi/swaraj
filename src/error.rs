use std::fmt;

#[derive(Debug)]
pub enum SwarajError {
    LexError(String),
    ParseError(String),
    RuntimeError(String),
    IoError(std::io::Error),
}

impl fmt::Display for SwarajError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            SwarajError::LexError(msg) => write!(f, "Lexer error: {}", msg),
            SwarajError::ParseError(msg) => write!(f, "Parse error: {}", msg),
            SwarajError::RuntimeError(msg) => write!(f, "Runtime error: {}", msg),
            SwarajError::IoError(err) => write!(f, "IO error: {}", err),
        }
    }
}

impl std::error::Error for SwarajError {}

impl From<std::io::Error> for SwarajError {
    fn from(err: std::io::Error) -> Self {
        SwarajError::IoError(err)
    }
}

impl From<crate::interpreter::RuntimeError> for SwarajError {
    fn from(err: crate::interpreter::RuntimeError) -> Self {
        SwarajError::RuntimeError(err.message)
    }
}
