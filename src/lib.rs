mod git;
pub mod task;
use std::{collections::HashMap, fs, io::Read, path::Path};

use log::{error, info};

#[derive(Debug, serde::Deserialize)]
pub struct Application {
    name: String,

    remote: String,
    branch: String,

    #[serde(default)]
    tasks: HashMap<String, task::Task>,
    #[serde(default)]
    // TODO: deprecate this field when implementing task graph. or make it optional
    execution_order: Vec<String>,
}

pub fn build_from_toml(path: &Path) -> Result<Application, impl serde::de::Error> {
    let mut f = fs::File::open(path).unwrap();
    let mut s = String::new();
    f.read_to_string(&mut s).unwrap();
    toml::from_str(s.as_str())
}

impl Application {
    pub fn sync(&mut self) {
        let mut dest = std::env::current_dir().unwrap();
        dest.push(&self.name);
        let exists = fs::exists(&dest).unwrap_or_default();
        if exists {
            match fs::remove_dir_all(&dest) {
                Ok(_val) => {}
                Err(err) => {
                    error!("{}", err);
                    return;
                }
            }
        }
        match git::get_repo(&self, dest.as_path()) {
            Ok(_repo) => {
                info!("clone branch {} of {}", self.branch, self.name);
            }
            Err(err) => {
                error!("failed to clone branch {} of {}", self.branch, self.name);
                error!("{}", err.message());
            }
        }
    }
    pub fn execute_all(&mut self) {
        let current_dir = std::env::current_dir().unwrap();
        let mut target_dir = current_dir.clone();
        target_dir.push(&self.name);
        let _ = std::env::set_current_dir(target_dir.as_path());

        info!("starting in-order execution for {}", self.name);
        for k in &(self.execution_order) {
            if let Some(t) = self.tasks.get_mut(k) {
                info!("executing task {}", k);
                t.execute();
            } else {
                error!("failed to unwrap {}.tasks.{}", self.name, k);
                break;
            }
        }

        let _ = std::env::set_current_dir(current_dir);
    }

    pub fn execute_one(&mut self, task_string: &str) {
        let current_dir = std::env::current_dir().unwrap();
        let mut target_dir = current_dir.clone();
        target_dir.push(&self.name);
        let _ = std::env::set_current_dir(target_dir.as_path());

        if let Some(t) = self.tasks.get_mut(task_string) {
            t.execute();
        } else {
            error!("failed to unwrap {}.tasks.{}", self.name, task_string);
        }

        let _ = std::env::set_current_dir(current_dir);
    }
}
