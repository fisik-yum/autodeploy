use core::fmt;
use std::{io, process::Command};

#[derive(Debug, serde::Deserialize)]
pub struct Task {
    pub runner: String,
    #[serde(skip)]
    complete: bool,
}

#[derive(Debug)]
pub struct Error {
    pub message: String,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)
    }
}
impl From<io::Error> for Error {
    fn from(value: io::Error) -> Self {
        Self {
            message: value.kind().to_string(),
        }
    }
}
impl Task {
    pub fn execute(&mut self) -> Result<bool, Error> {
        self.complete = false;
        let cmd = Command::new("bash")
            .arg("-c")
            .args([&self.runner])
            .status()?;
        Ok(cmd.success())
    }
}
