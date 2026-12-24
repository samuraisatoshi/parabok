use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use parabok_domain::Result;

use crate::clock::SystemClock;
use crate::db::Db;
use crate::git::GitProcess;
use crate::graph::Graph;
use crate::objects::Objects;
use crate::scan::WorkspaceFs;

pub struct Opened {
    pub repo: PathBuf,
    pub objects: Arc<Objects>,
    pub graph: Arc<Graph>,
    pub files: Arc<WorkspaceFs>,
    pub clock: Arc<SystemClock>,
    pub git: Arc<GitProcess>,
}

pub fn init_repo(repo: &Path) -> Result<Opened> {
    let parabok = repo.join(".parabok");
    if parabok.exists() {
        return Err(
            parabok_domain::coded(&parabok_domain::ALREADY_EXISTS, "repo already initialized")
                .ctx("path", repo.display().to_string()),
        );
    }
    fs::create_dir_all(&parabok).map_err(|err| crate::error::io_err(err, "create", &parabok))?;
    open_parabok(repo)
}

pub fn open_repo(repo: &Path) -> Result<Opened> {
    let database = repo.join(".parabok").join("graph.sqlite");
    if !database.is_file() {
        return Err(
            parabok_domain::coded(&parabok_domain::REPO_NOT_FOUND, "parabok repo not found")
                .ctx("path", repo.display().to_string()),
        );
    }
    open_parabok(repo)
}

pub fn find_repo(start: &Path) -> Result<PathBuf> {
    let mut current =
        fs::canonicalize(start).map_err(|err| crate::error::io_err(err, "canonicalize", start))?;
    loop {
        if current.join(".parabok").join("graph.sqlite").is_file() {
            return Ok(current);
        }
        if !current.pop() {
            break;
        }
    }
    Err(
        parabok_domain::coded(&parabok_domain::REPO_NOT_FOUND, "parabok repo not found")
            .ctx("start", start.display().to_string()),
    )
}

fn open_parabok(repo: &Path) -> Result<Opened> {
    let parabok = repo.join(".parabok");
    let db = Arc::new(Db::open(&parabok.join("graph.sqlite"))?);
    let objects = Arc::new(Objects::open(Arc::clone(&db), parabok)?);
    Ok(Opened {
        repo: repo.to_path_buf(),
        objects,
        graph: Arc::new(Graph::new(db)),
        files: Arc::new(WorkspaceFs),
        clock: Arc::new(SystemClock::default()),
        git: Arc::new(GitProcess),
    })
}
