use std::path;

use git2::{self};

use crate::Application;
#[allow(dead_code)]
pub fn get_repo(app: &Application, dest: &path::Path) -> Result<git2::Repository, git2::Error> {
    let mut fo = git2::FetchOptions::new();
    fo.depth(1);

    let mut builder = git2::build::RepoBuilder::new();
    builder.fetch_options(fo);
    builder.branch(&app.branch);

    // TODO: decide whether to let errors cascade down or just return a repo object
    builder.clone(&app.remote, dest)
}

#[allow(dead_code, unused_variables)]
pub fn apply_patch(rep: &git2::Repository, patch: &path::Path) {}
