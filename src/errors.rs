//! The one error type the crate raises, carrying the refusal message.

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StillgateError {
    pub message: String,
}

pub type DeadgateError = StillgateError;

impl StillgateError {
    pub fn new(message: impl Into<String>) -> Self {
        StillgateError {
            message: message.into(),
        }
    }
}

impl fmt::Display for StillgateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for StillgateError {}
