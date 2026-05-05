use std::process::Command;

#[derive(Debug, serde::Deserialize)]
pub struct Task {
    pub runner: String,
    #[serde(skip)]
    complete: bool,
}

impl Task {
    pub fn execute(&mut self) {
        self.complete = false;
        let cmd = Command::new("bash")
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
