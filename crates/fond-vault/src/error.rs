use std::path::PathBuf;

/// Errors from git-backed vault operations and filesystem watching.
#[derive(Debug, thiserror::Error)]
pub enum VaultError {
    #[error("git error: {0}")]
    Git(#[from] git2::Error),

    #[error("i/o error at {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("push failed: {0}")]
    Push(String),

    /// The folder is inside a shared Fond folder (`Documents/fond-<name>`), whose repository
    /// belongs to every Fond app: committing or starting a repository there is the Fond
    /// folder's job, through fond-backup, never a plain vault's.
    #[error("{0} is inside a Fond folder, which backs itself up")]
    InsideFondFolder(PathBuf),

    #[error("filesystem watch error: {0}")]
    Watch(String),
}

pub type Result<T> = std::result::Result<T, VaultError>;
