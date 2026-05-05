mod git;
mod task;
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
    #[serde(skip)]
    active: bool,
}

impl Application {
    pub fn sync(&mut self) {
        let mut dest = std::env::current_dir().unwrap();
        dest.push(&self.name);
        match git::get_repo(&self, dest.as_path()) {
            Ok(_repo) => {
                info!("clone branch {} of {}", self.branch, self.name);
                self.active = true;
            }
            Err(err) => {
                error!("failed to clone branch {} of {}", self.branch, self.name);
                error!("{}", err.message());
                self.active = false;
            }
        }
    }
    pub fn execute_all(&mut self) {
        if !self.active {
            return;
        }

        let current_dir = std::env::current_dir().unwrap();
        let mut target_dir = current_dir.clone();
        target_dir.push(&self.name);
        let _ = std::env::set_current_dir(target_dir.as_path());
        info!("starting in-order execution for {}", self.name);
        for k in &(self.execution_order) {
            if let Some(t) = self.tasks.get_mut(k) {
                t.execute();
            } else {
                error!("failed to unwrap {}.tasks.{}", self.name, k);
                break;
            }
        }
        let _ = std::env::set_current_dir(current_dir);
    }

    pub fn execute_one(&mut self, task_string: &str) {
        if let Some(t) = self.tasks.get_mut(task_string) {
            t.execute();
        } else {
            error!("failed to unwrap {}.tasks.{}", self.name, task_string);
        }
    }
}

// NOTE: not great looking code but hopefully does the job
#[allow(dead_code)]
pub fn read_application_config(path: &Path) -> Option<Application> {
    let mut f = fs::File::open(path).unwrap();
    let mut s = String::new();
    f.read_to_string(&mut s).unwrap();
    let app: Application = toml::from_str(s.as_str()).unwrap();
    Some(app)
}
