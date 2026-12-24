use std::fmt;

use crate::error_code::ErrorCode;

/// Every error carries a catalog code; hint and retry flag come from it.
/// Display output does not include them; agents read them as fields.
#[derive(Debug)]
pub struct Error {
    code: ErrorCode,
    message: String,
    context: Vec<(String, String)>,
}

impl Error {
    pub(crate) fn with_code(code: ErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            context: Vec::new(),
        }
    }

    pub fn ctx(mut self, key: impl Into<String>, value: impl fmt::Display) -> Self {
        self.context.push((key.into(), value.to_string()));
        self
    }

    pub fn code(&self) -> ErrorCode {
        self.code
    }

    pub fn hint(&self) -> &'static str {
        self.code.hint()
    }

    pub fn retryable(&self) -> bool {
        self.code.retryable()
    }

    pub fn message(&self) -> &str {
        &self.message
    }

    pub fn context(&self) -> &[(String, String)] {
        &self.context
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.message)?;
        for (key, value) in &self.context {
            write!(f, " {key}={value}")?;
        }
        Ok(())
    }
}

impl std::error::Error for Error {}

pub type Result<T> = std::result::Result<T, Error>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn code_is_always_present_and_display_is_unchanged() {
        let plain = Error::with_code(ErrorCode::InvalidInput, "boom").ctx("op", "x");
        assert_eq!(plain.code().id(), "invalid_input");
        assert!(!plain.retryable());
        assert_eq!(plain.to_string(), "boom op=x");

        let coded = Error::with_code(ErrorCode::StoreBusy, "busy");
        assert_eq!(coded.code().id(), "store_busy");
        assert_eq!(coded.hint(), ErrorCode::StoreBusy.hint());
        assert!(coded.retryable());
        assert_eq!(coded.to_string(), "busy");
    }
}
