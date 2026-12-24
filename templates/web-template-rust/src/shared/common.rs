use std::fmt;

use uuid::Uuid;

/// A random-code error.
#[derive(Debug)]
pub struct CommonError(String);

impl fmt::Display for CommonError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for CommonError {}

/// Small helpers shared by every handler.
pub struct Common;

impl Common {
    /// Return a random version 4 UUID.
    pub fn uuid(&self) -> String {
        Uuid::new_v4().to_string()
    }

    /// Return `length` random hexadecimal characters.
    pub fn random_code(&self, length: usize) -> Result<String, CommonError> {
        if length == 0 {
            return Err(CommonError("length must be at least 1".to_owned()));
        }
        let mut code = String::with_capacity(length);
        while code.len() < length {
            code.push_str(&Uuid::new_v4().simple().to_string());
        }
        code.truncate(length);
        Ok(code)
    }
}
