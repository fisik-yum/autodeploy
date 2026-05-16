use core::fmt;
use std::process::Command;

#[derive(Debug, serde::Deserialize)]
pub struct Task {
    pub runner: String,

    #[serde(skip, default)]
    complete: bool,
    /*
     * NOTE:
     * pre and post hooks;
     * possibly deprecate this in the near future,
     * as we transition to a task graph
     */
    #[serde(skip, default)]
    pub depends: Vec<String>,
}

#[derive(Debug)]
pub struct Error {
    message: String,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl Task {
    pub fn execute(&mut self, shell: &str) {
        self.complete = false;
        let cmd = Command::new(shell)
            .arg("-c")
            .args([&self.runner])
            .status()
            .expect("failed to execute runner");
        if cmd.success() {
            self.complete = true;
        } else {
            self.complete = false;
        }
    }
}
