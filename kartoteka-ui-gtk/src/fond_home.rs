//! The library in the shared Fond folder (`Documents/fond-<name>/Kartoteka`), through
//! fond-core's `fond-backup`.
//!
//! A library there has no repository of its own: the Fond folder's one repository holds it,
//! beside the other Fond apps' folders, and backs up to one private GitHub repository,
//! `fond-<name>`. Kartoteka commits only its own subfolder (`.gitignore` still keeps
//! `attachments/` and `.kartoteka/` out), and a backup brings in another computer's changes
//! only where nothing changed here, never force-pushing.
//!
//! Moving in copies the library, checks every file, and only then switches; the old library
//! and its repository are left as they are, so "Use Old Library Again" is always possible.
//!
//! Everything here blocks (git, the keyring, GitHub): run it on a worker thread.

use std::path::{Path, PathBuf};

use fond_backup::{Author, BackupError, CommitOptions, FondFolder, Profile, Remote};

/// Kartoteka's subfolder in the Fond folder.
pub const APP: &str = "Kartoteka";

/// The Fond folder holding the library at `root`, when `root` is Kartoteka's subfolder of
/// one (and has no repository of its own).
pub fn fond_folder_of(root: &Path) -> Option<FondFolder> {
    if root.file_name()? != APP || root.join(".git").exists() {
        return None;
    }
    let lock_dir = fond_backup::fond_dir()?;
    FondFolder::open(root.parent()?, &lock_dir).ok()
}

/// What to call the library at `path` in the window's title and the library list: its
/// folder's name, or, for the one in the Fond folder (always named `Kartoteka`), the name it
/// had before it moved in, marked as the Fond folder's.
pub fn library_label(path: &Path) -> String {
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("library")
        .to_string();
    let in_fond = name == APP && path.parent().is_some_and(fond_vault::is_fond_folder);
    if !in_fond {
        return name;
    }
    match old_library().as_deref().and_then(Path::file_name) {
        Some(old) => format!("{} (Fond folder)", old.to_string_lossy()),
        None => "Fond folder".to_string(),
    }
}

/// The person's Fond profile, if they have chosen a Fond name (in Porog).
pub fn profile() -> Option<Profile> {
    Profile::load(&fond_backup::fond_dir()?).ok().flatten()
}

/// Where the library was before it moved in, if it did.
pub fn old_library() -> Option<PathBuf> {
    profile()?.moved_from.get(APP).cloned()
}

/// When the library's own folder last changed in a Fond commit: its last backup. Another
/// app's commit doesn't count.
pub fn last_change(folder: &FondFolder) -> Option<i64> {
    folder.last_change(APP).ok().flatten()
}

fn author() -> Result<Author, String> {
    let id = fond_vault::Identity::from_git_config().map_err(|_| {
        "Backups need a name and email to record who made each change, and git doesn't have \
         them yet."
            .to_string()
    })?;
    Ok(Author {
        name: id.name,
        email: id.email,
    })
}

/// What one backup of the Fond folder did.
#[derive(Debug, Default)]
pub struct Backed {
    /// A new commit of the library's own files was made.
    pub committed: bool,
    /// Files left out because they're too large for GitHub.
    pub too_large: Vec<String>,
    /// Files that came in from another computer.
    pub brought_in: usize,
    /// GitHub now has everything (false when there was no sign-in to push with).
    pub pushed: bool,
}

/// Commit the library's own files, then, with a sign-in, back the whole Fond folder up.
pub fn back_up(folder: &FondFolder, token: Option<&str>) -> Result<Backed, String> {
    let author = author()?;
    let committed = folder
        .commit_app(APP, &author, &CommitOptions::default())
        .map_err(|e| explain(&e))?;
    let mut backed = Backed {
        committed: committed.commit.is_some(),
        too_large: committed.too_large,
        ..Backed::default()
    };
    if let Some(token) = token {
        let remote = Remote {
            url: repo_url(token)?,
            token: Some(token.to_string()),
        };
        let synced = folder.sync(&remote, &author).map_err(|e| explain(&e))?;
        backed.brought_in = synced.brought_in.len();
        backed.pushed = synced.pushed;
    }
    Ok(backed)
}

/// Commit the library's own files only, with no GitHub step ("Save a version…").
pub fn commit(folder: &FondFolder) -> Result<Backed, String> {
    back_up(folder, None)
}

/// The Fond folder's backup repository: the one the profile records, or a new private
/// `fond-<name>` made now (and recorded) on the first backup.
fn repo_url(token: &str) -> Result<String, String> {
    let fond_dir = fond_backup::fond_dir().ok_or("there's no home folder")?;
    let profile = Profile::load(&fond_dir)
        .map_err(|e| e.to_string())?
        .ok_or("there's no Fond name yet")?;
    if let Some(url) = profile.repo.clone() {
        return Ok(url);
    }
    let url = fond_github::ensure_private_repo(APP, token, &profile.repo_name()).map_err(|e| {
        if e.is_unauthorized() {
            "your GitHub sign-in has expired; sign in again".to_string()
        } else if e.is_offline() {
            "GitHub can't be reached; you may be offline".to_string()
        } else {
            e.to_string()
        }
    })?;
    // Read again before saving, so a change Porog made meanwhile isn't lost.
    let mut latest = Profile::load(&fond_dir)
        .map_err(|e| e.to_string())?
        .ok_or("there's no Fond name yet")?;
    latest.repo = Some(url.clone());
    latest.save(&fond_dir).map_err(|e| e.to_string())?;
    Ok(url)
}

/// A fond-backup error as a sentence.
pub fn explain(e: &BackupError) -> String {
    match e {
        BackupError::FolderMissing(p) => format!(
            "your Fond folder isn't at {} any more; Kartoteka won't make a new one in its place",
            p.display()
        ),
        BackupError::MassDeletion {
            deleted, tracked, ..
        } => format!(
            "{deleted} of the library's {tracked} files are gone, so nothing was backed up \
             (in case that was a mistake)"
        ),
        BackupError::BothChanged(files) => format!(
            "the same files changed here and on another computer ({}); nothing was \
             overwritten",
            files.join(", ")
        ),
        BackupError::LocalEditsInTheWay(files) => format!(
            "another computer changed files that have unsaved changes here ({}); nothing \
             was overwritten",
            files.join(", ")
        ),
        BackupError::NestedRepo(p) => format!(
            "{} has a repository of its own inside the Fond folder, so nothing was backed up",
            p.display()
        ),
        BackupError::SignInExpired => "your GitHub sign-in has expired; sign in again".into(),
        BackupError::Offline(_) => "GitHub can't be reached; you may be offline".into(),
        BackupError::LockBusy => "another Fond app is backing up; try again shortly".into(),
        BackupError::TargetNotEmpty(p) => format!(
            "{} already holds a library, from an earlier move; nothing was copied over it",
            p.display()
        ),
        other => other.to_string(),
    }
}

/// What a move into the Fond folder did.
pub struct MovedIn {
    /// The library's new home.
    pub dir: PathBuf,
    pub files: usize,
    /// The old library's last backup to its own repository didn't run (the reason).
    pub old_backup_skipped: Option<String>,
    /// The first backup of the Fond folder didn't run (the reason).
    pub fond_backup_skipped: Option<String>,
}

/// Move the library at `old` into the Fond folder: back the old library up one last time if
/// it has a GitHub backup, check there's room, copy and check every file, record the move,
/// and back the Fond folder up if signed in. `old` is only read.
pub fn move_in(old: &Path, token: Option<&str>) -> Result<MovedIn, String> {
    let fond_dir = fond_backup::fond_dir().ok_or("there's no home folder")?;
    if profile().is_none() {
        return Err("choose your Fond name in Porog first (menu, Your Fond)".into());
    }
    if fond_vault::fond_folder_around(old).is_some() {
        return Err("this library is already in a Fond folder".into());
    }

    let old_backup_skipped = final_old_backup(old, token);
    check_room(old, &fond_dir)?;

    let author = author()?;
    let moved = fond_backup::move_app_in(&fond_dir, APP, old, &author).map_err(|e| explain(&e))?;

    let fond_backup_skipped = match token {
        None => Some("you're not signed in to GitHub".to_string()),
        Some(token) => match FondFolder::open(&moved.root, &fond_dir) {
            Ok(folder) => back_up(&folder, Some(token)).err(),
            Err(e) => Some(explain(&e)),
        },
    };
    Ok(MovedIn {
        dir: moved.dir,
        files: moved.files,
        old_backup_skipped,
        fond_backup_skipped,
    })
}

/// The old library's last backup to its own GitHub repository, before it's left behind.
/// `None` when it ran or there was nothing to back up to; otherwise why it didn't.
fn final_old_backup(old: &Path, token: Option<&str>) -> Option<String> {
    let vault = fond_vault::Vault::open(old).ok()?;
    if !same_dir(vault.workdir(), old) {
        // The library sits inside some other repository: not Kartoteka's backup to run.
        return None;
    }
    vault.remote_url("origin")?;
    let Some(token) = token else {
        return Some("you're not signed in to GitHub".into());
    };
    let run = || -> Result<(), fond_vault::VaultError> {
        if !vault.status()?.is_clean() {
            let who = fond_vault::Identity::from_git_config()?;
            vault.stage_all()?;
            vault.commit("Last backup before moving into the Fond folder", &who)?;
        }
        vault.push_github("origin", token)
    };
    run().err().map(|e| e.to_string())
}

fn same_dir(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        _ => a == b,
    }
}

/// The copy needs as much room as the library takes (PDFs and EPUBs included), plus some to
/// spare. Refuse before copying rather than fill the disk halfway through.
fn check_room(old: &Path, fond_dir: &Path) -> Result<(), String> {
    let need: u64 = walkdir::WalkDir::new(old)
        .into_iter()
        .filter_entry(|e| e.file_name() != ".git")
        .filter_map(Result::ok)
        .filter(|e| e.file_type().is_file())
        .filter_map(|e| e.metadata().ok())
        .map(|m| m.len())
        .sum();
    let target = profile()
        .map(|p| p.folder)
        .unwrap_or_else(|| fond_dir.to_path_buf());
    let probe = target
        .ancestors()
        .find(|d| d.exists())
        .unwrap_or(fond_dir)
        .to_path_buf();
    let Some(free) = free_bytes(&probe) else {
        return Ok(()); // can't tell: the copy itself still fails cleanly if the disk fills
    };
    let spare = 200 * 1024 * 1024;
    if free < need.saturating_add(spare) {
        return Err(format!(
            "the library takes {}, and only {} is free there",
            human(need),
            human(free)
        ));
    }
    Ok(())
}

fn free_bytes(path: &Path) -> Option<u64> {
    use std::os::unix::ffi::OsStrExt;
    let c = std::ffi::CString::new(path.as_os_str().as_bytes()).ok()?;
    let mut st: libc::statvfs = unsafe { std::mem::zeroed() };
    // SAFETY: `c` is a valid NUL-terminated path and `st` a properly sized out-parameter.
    let rc = unsafe { libc::statvfs(c.as_ptr(), &mut st) };
    (rc == 0).then(|| st.f_bavail as u64 * st.f_frsize as u64)
}

fn human(bytes: u64) -> String {
    const GB: f64 = 1024.0 * 1024.0 * 1024.0;
    const MB: f64 = 1024.0 * 1024.0;
    let b = bytes as f64;
    if b >= GB {
        format!("{:.1} GB", b / GB)
    } else {
        format!("{:.0} MB", (b / MB).ceil())
    }
}

/// Switch back to the library as it was before it moved in. Nothing is deleted: the copy in
/// the Fond folder stays, and so does its backup.
pub fn move_back() -> Result<PathBuf, String> {
    let fond_dir = fond_backup::fond_dir().ok_or("there's no home folder")?;
    let old = fond_backup::move_app_back(&fond_dir, APP)
        .map_err(|e| explain(&e))?
        .ok_or("the library didn't move in from another folder")?;
    if !old.is_dir() {
        return Err(format!(
            "the old library isn't at {} any more",
            old.display()
        ));
    }
    Ok(old)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_read_plainly() {
        assert_eq!(human(5 * 1024 * 1024), "5 MB");
        assert_eq!(human(3 * 1024 * 1024 * 1024 / 2), "1.5 GB");
    }

    /// The library's own `.gitignore` still keeps PDFs, EPUBs and the search index out of
    /// the Fond folder's commits, as it did in the library's own repository.
    #[test]
    fn attachments_and_the_index_stay_out_of_fond_commits() {
        let tmp = std::env::temp_dir().join(format!("kartoteka-fond-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        let root = tmp.join("fond-svoboda");
        let me = Author {
            name: "Test".into(),
            email: "test@example.com".into(),
        };
        let folder = FondFolder::create(&root, &tmp.join("lock"), "svoboda", &me).unwrap();
        let lib = root.join(APP);
        for (rel, text) in [
            (".gitignore", "attachments/\n.kartoteka/\n"),
            ("entries/rivera2024.yml", "title: Grace\n"),
            ("attachments/rivera2024.pdf", "%PDF"),
            (".kartoteka/index/meta.json", "{}"),
        ] {
            let path = lib.join(rel);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        }
        folder
            .commit_app(APP, &me, &CommitOptions::default())
            .unwrap();

        let repo = fond_vault::git2::Repository::open(&root).unwrap();
        let tree = repo.head().unwrap().peel_to_tree().unwrap();
        assert!(tree
            .get_path(Path::new("Kartoteka/entries/rivera2024.yml"))
            .is_ok());
        assert!(tree.get_path(Path::new("Kartoteka/.gitignore")).is_ok());
        assert!(tree.get_path(Path::new("Kartoteka/attachments")).is_err());
        assert!(tree.get_path(Path::new("Kartoteka/.kartoteka")).is_err());
        assert!(last_change(&folder).is_some());
        std::fs::remove_dir_all(&tmp).unwrap();
    }

    #[test]
    fn free_space_is_read_for_a_real_folder() {
        assert!(free_bytes(Path::new("/")).is_some());
        assert!(free_bytes(Path::new("/no/such/folder/here")).is_none());
    }
}
