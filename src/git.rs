use std::{fs, io::Read, path};

use git2::{self};

#[derive(Debug, serde::Deserialize)]
pub struct RepositoryConfig {
    pub url: String,
    pub branch: String,
}

#[allow(dead_code)]
pub fn get_repo(
    repo_config: &RepositoryConfig,
    dest: &path::Path,
) -> Result<git2::Repository, git2::Error> {
    let mut fo = git2::FetchOptions::new();
    fo.depth(1);

    let mut builder = git2::build::RepoBuilder::new();
    builder.fetch_options(fo);
    builder.branch(&repo_config.branch);

    // TODO: decide whether to let errors cascade down or just return a repo object
    builder.clone(&repo_config.url, dest)
}

#[allow(dead_code, unused_variables)]
pub fn apply_patch(repo: &git2::Repository, patch: &path::Path) {
    // read in patch
    let mut file = fs::File::open(patch).unwrap();
    let mut buf: Vec<u8> = vec![];
    let _ = file.read_to_end(&mut buf); // TODO: fix this
    let diff = git2::Diff::from_buffer(buf.as_mut_slice()).unwrap();

    // application options
    repo.apply(&diff, git2::ApplyLocation::Both, None).unwrap();
}
