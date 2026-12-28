//! In-process git operations via libgit2 (vendored). We never shell out to `git` — it is
//! not assumed present on the Windows machines (`docs/ARCHITECTURE.md` §7).

use std::path::{Path, PathBuf};

use git2::{IndexAddOption, Repository, Status, StatusOptions};

use crate::error::{Result, VaultError};

/// The commit author/committer identity.
#[derive(Debug, Clone)]
pub struct Identity {
    pub name: String,
    pub email: String,
}

impl Identity {
    /// Read `user.name`/`user.email` from the effective git configuration (repo, then
    /// global). Errors if either is unset.
    pub fn from_git_config() -> Result<Identity> {
        let cfg = git2::Config::open_default()?;
        Ok(Identity {
            name: cfg.get_string("user.name")?,
            email: cfg.get_string("user.email")?,
        })
    }
}

/// A structured working-tree status. Paths are relative to the work directory. A path can
/// appear in more than one bucket (e.g. staged *and* unstaged when edited after staging).
#[derive(Debug, Default, Clone)]
pub struct VaultStatus {
    pub staged: Vec<String>,
    pub unstaged: Vec<String>,
    pub untracked: Vec<String>,
    pub conflicted: Vec<String>,
}

impl VaultStatus {
    pub fn is_clean(&self) -> bool {
        self.staged.is_empty()
            && self.unstaged.is_empty()
            && self.untracked.is_empty()
            && self.conflicted.is_empty()
    }
}

/// A git-backed vault at a work directory.
pub struct Vault {
    repo: Repository,
    workdir: PathBuf,
}

impl Vault {
    /// Initialise a new repository at `path` (creating it if needed). Refused inside a Fond
    /// folder, where a repository of its own would stop the Fond folder's backup.
    pub fn init(path: impl AsRef<Path>) -> Result<Vault> {
        let path = path.as_ref();
        if fond_folder_around(path).is_some() {
            return Err(VaultError::InsideFondFolder(path.to_path_buf()));
        }
        let repo = Repository::init(path)?;
        Self::from_repo(repo)
    }

    /// Open an existing repository, discovering it from `path` upward. A Fond folder, at or
    /// above `path`, is refused, not opened: its repository holds every Fond app's files, so
    /// staging "everything" there would sweep in other apps' work.
    pub fn open(path: impl AsRef<Path>) -> Result<Vault> {
        let path = path.as_ref();
        let repo = Repository::discover(path)?;
        if let Some(workdir) = repo.workdir() {
            if is_fond_folder(workdir) {
                return Err(VaultError::InsideFondFolder(path.to_path_buf()));
            }
        }
        Self::from_repo(repo)
    }

    fn from_repo(repo: Repository) -> Result<Vault> {
        let workdir = repo
            .workdir()
            .ok_or_else(|| VaultError::Watch("bare repositories are not supported".into()))?
            .to_path_buf();
        Ok(Vault { repo, workdir })
    }

    pub fn workdir(&self) -> &Path {
        &self.workdir
    }

    /// Stage specific paths (relative to the work directory).
    pub fn stage(&self, paths: &[impl AsRef<Path>]) -> Result<()> {
        let mut index = self.repo.index()?;
        for p in paths {
            let p = p.as_ref();
            // A path that no longer exists (deleted, or the old name of a rename) is staged
            // as a removal instead of failing the whole call.
            if self.workdir.join(p).exists() {
                index.add_path(p)?;
            } else {
                index.remove_path(p)?;
            }
        }
        index.write()?;
        Ok(())
    }

    /// Stage everything, honouring `.gitignore` (so `attachments/` and `.kartoteka/` are
    /// never staged) — including *deletions*. `add_all` alone only adds/updates, so a file
    /// removed from the working tree stayed in every later commit and reappeared on restore;
    /// `update_all` is what drops index entries whose files are gone.
    pub fn stage_all(&self) -> Result<()> {
        let mut index = self.repo.index()?;
        index.add_all(["*"].iter(), IndexAddOption::DEFAULT, None)?;
        index.update_all(["*"].iter(), None)?;
        index.write()?;
        Ok(())
    }

    /// Commit the current index. Handles the first (unborn HEAD) commit. Returns the new
    /// commit's id as a hex string.
    pub fn commit(&self, message: &str, who: &Identity) -> Result<String> {
        let sig = git2::Signature::now(&who.name, &who.email)?;
        let mut index = self.repo.index()?;
        let tree_oid = index.write_tree()?;
        let tree = self.repo.find_tree(tree_oid)?;

        // Only a genuinely unborn HEAD means "first commit". Any other failure (corrupt or
        // dangling HEAD) used to fall through to a parentless root commit, orphaning history.
        let parents: Vec<git2::Commit> = match self.repo.head() {
            Ok(head) => vec![head.peel_to_commit()?],
            Err(e) if e.code() == git2::ErrorCode::UnbornBranch => Vec::new(),
            Err(e) => return Err(e.into()),
        };
        let parent_refs: Vec<&git2::Commit> = parents.iter().collect();

        let oid = self
            .repo
            .commit(Some("HEAD"), &sig, &sig, message, &tree, &parent_refs)?;
        Ok(oid.to_string())
    }

    /// When the newest commit on HEAD was made, in seconds since the Unix epoch — `None` for a
    /// repository with no commits yet. Kartoteka shows it as the library's last backup.
    pub fn last_commit_time(&self) -> Option<i64> {
        let commit = self.repo.head().ok()?.peel_to_commit().ok()?;
        Some(commit.time().seconds())
    }

    /// The URL of a named remote, if it exists.
    pub fn remote_url(&self, name: &str) -> Option<String> {
        self.repo
            .find_remote(name)
            .ok()
            .and_then(|r| r.url().map(|s| s.to_string()))
    }

    /// Create or update a remote to point at `url`.
    pub fn set_remote(&self, name: &str, url: &str) -> Result<()> {
        if self.repo.find_remote(name).is_ok() {
            self.repo.remote_set_url(name, url)?;
        } else {
            self.repo.remote(name, url)?;
        }
        Ok(())
    }

    /// Push the current branch to a GitHub remote over HTTPS, authenticating with an OAuth
    /// token (`x-access-token:<token>`). In-process via libgit2 — never shells out to `git`
    /// (`docs/ARCHITECTURE.md` §7). The remote's URL must be an `https://github.com/…` URL.
    pub fn push_github(&self, remote_name: &str, token: &str) -> Result<()> {
        let head = self.repo.head()?;
        if !head.is_branch() {
            return Err(VaultError::Push(
                "HEAD is detached — check out a branch before pushing".into(),
            ));
        }
        let branch = head
            .shorthand()
            .ok_or_else(|| VaultError::Push("current branch name is not valid UTF-8".into()))?
            .to_string();

        let mut remote = self.repo.find_remote(remote_name)?;

        let token = token.to_string();
        let mut callbacks = git2::RemoteCallbacks::new();
        let attempts = std::rc::Rc::new(std::cell::Cell::new(0u32));
        let attempts_cb = attempts.clone();
        callbacks.credentials(move |_url, _username, allowed| {
            attempts_cb.set(attempts_cb.get() + 1);
            if attempts_cb.get() > 1 {
                return Err(git2::Error::from_str(
                    "GitHub rejected the stored token — it may have expired or been revoked; \
                     sign in again",
                ));
            }
            if allowed.contains(git2::CredentialType::USER_PASS_PLAINTEXT) {
                git2::Cred::userpass_plaintext("x-access-token", &token)
            } else {
                Err(git2::Error::from_str(
                    "only token (HTTPS) auth is supported",
                ))
            }
        });

        // libgit2's `push` returns Ok even when the server rejects the ref (non-fast-forward,
        // protected branch, hook decline) — that only shows up in this callback. Without it
        // a rejected push was reported to the user as a success.
        let rejection: std::rc::Rc<std::cell::RefCell<Option<String>>> = Default::default();
        {
            let rejection = rejection.clone();
            callbacks.push_update_reference(move |reference, status| {
                if let Some(msg) = status {
                    *rejection.borrow_mut() = Some(format!("{reference}: {msg}"));
                }
                Ok(())
            });
        }
        let mut options = git2::PushOptions::new();
        options.remote_callbacks(callbacks);

        let refspec = format!("refs/heads/{branch}:refs/heads/{branch}");
        remote.push(&[refspec.as_str()], Some(&mut options))?;
        if let Some(msg) = rejection.borrow_mut().take() {
            return Err(VaultError::Push(format!(
                "GitHub rejected the push ({msg}). If you have edited this library elsewhere, \
                 the remote has changes this copy doesn't."
            )));
        }
        Ok(())
    }

    /// Structured working-tree status.
    pub fn status(&self) -> Result<VaultStatus> {
        let mut opts = StatusOptions::new();
        opts.include_untracked(true).recurse_untracked_dirs(true);
        let statuses = self.repo.statuses(Some(&mut opts))?;

        let staged_mask = Status::INDEX_NEW
            | Status::INDEX_MODIFIED
            | Status::INDEX_DELETED
            | Status::INDEX_RENAMED
            | Status::INDEX_TYPECHANGE;
        let unstaged_mask =
            Status::WT_MODIFIED | Status::WT_DELETED | Status::WT_RENAMED | Status::WT_TYPECHANGE;

        let mut out = VaultStatus::default();
        for entry in statuses.iter() {
            let path = entry.path().unwrap_or_default().to_string();
            let st = entry.status();
            if st.is_conflicted() {
                out.conflicted.push(path);
                continue;
            }
            if st.intersects(staged_mask) {
                out.staged.push(path.clone());
            }
            if st.intersects(unstaged_mask) {
                out.unstaged.push(path.clone());
            }
            if st.contains(Status::WT_NEW) {
                out.untracked.push(path);
            }
        }
        Ok(out)
    }
}

/// The first line of a Fond folder's README, which fond-backup writes when it starts one.
const FOND_README_MARK: &str = "# Fond folder";

/// Whether `dir` is the root of a Fond folder (`Documents/fond-<name>`): a repository whose
/// README starts with fond-backup's mark.
pub fn is_fond_folder(dir: &Path) -> bool {
    dir.join(".git").exists()
        && std::fs::read_to_string(dir.join("README.md"))
            .map(|text| text.starts_with(FOND_README_MARK))
            .unwrap_or(false)
}

/// The Fond folder that holds `path`, or is `path`, if any — looking from `path` (or its
/// nearest existing ancestor) upward.
pub fn fond_folder_around(path: &Path) -> Option<PathBuf> {
    path.ancestors()
        .filter(|dir| dir.is_dir())
        .find(|dir| is_fond_folder(dir))
        .map(Path::to_path_buf)
}
