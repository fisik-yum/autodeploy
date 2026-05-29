mod git;
pub mod task;
use core::fmt;
use std::{
    collections::HashMap,
    fs::{self},
    io::{self, Read},
    path::Path,
};

use log::{error, info};

// base error types for root package
#[derive(Debug)]
// rename this to something better
pub enum Error {
    OsError(String),
    ExecError(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::OsError(msg) | Self::ExecError(msg) => {
                write!(f, "{}", msg)
            }
        }
    }
}

impl From<io::Error> for Error {
    fn from(value: io::Error) -> Self {
        return Self::OsError(value.kind().to_string());
    }
}

impl From<toml::de::Error> for Error {
    fn from(value: toml::de::Error) -> Self {
        return Self::OsError(value.message().to_string());
    }
}

impl From<git2::Error> for Error {
    fn from(value: git2::Error) -> Self {
        return Self::OsError(value.message().to_string());
    }
}

impl From<task::Error> for Error {
    fn from(value: task::Error) -> Self {
        return Self::ExecError(value.message);
    }
}

#[derive(Debug, serde::Deserialize)]
pub struct Application {
    name: String,
    #[serde(default)]
    tasks: HashMap<String, task::Task>,
    #[serde(default)]
    execution_order: Vec<String>,

    // external
    repo_config: git::RepositoryConfig,
}

impl Application {
    pub fn build_from_toml(path: &Path) -> Result<Application, Error> {
        let mut f = fs::File::open(path)?;
        let mut s = String::new();
        f.read_to_string(&mut s)?;
        Ok(toml::from_str(s.as_str())?)
    }
    pub fn sync(&mut self) -> Result<(), Error> {
        let mut dest = std::env::current_dir()?;
        dest.push(&self.name);
        let exists = fs::exists(&dest)?;
        if exists {
            fs::remove_dir_all(&dest)?;
        }
        git::get_repo(&self.repo_config, dest.as_path())?;
        info!("cloned branch {} of {}", self.repo_config.branch, self.name);
        Ok(())
    }
    pub fn execute_all(&mut self) -> Result<(), Error> {
        let current_dir = std::env::current_dir().unwrap();
        let mut target_dir = current_dir.clone();
        target_dir.push(&self.name);
        let _ = std::env::set_current_dir(target_dir.as_path());
        for k in &(self.execution_order) {
            if let Some(t) = self.tasks.get_mut(k) {
                info!("executing task {}", k);
                t.execute()?;
            } else {
                error!(
                    "failed to unwrap {}.tasks.{} . Does it exist?",
                    self.name, k
                );
                return Err(Error::ExecError(format!("Non-existent key {}", k)));
            }
        }

        std::env::set_current_dir(current_dir)?;
        Ok(())
    }

    pub fn execute_one(&mut self, task_string: &str) -> Result<(), Error> {
        let current_dir = std::env::current_dir()?;
        let mut target_dir = current_dir.clone();
        target_dir.push(&self.name);
        std::env::set_current_dir(target_dir.as_path())?;

        if let Some(t) = self.tasks.get_mut(task_string) {
            t.execute()?;
        } else {
            error!("failed to unwrap {}.tasks.{}", self.name, task_string);
            return Err(Error::ExecError(format!(
                "Failed to execute task {}. Does it exist?",
                task_string
            )));
        }

        std::env::set_current_dir(current_dir)?;
        Ok(())
    }
}
