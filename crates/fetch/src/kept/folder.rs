//! The kept folder as a whole: what it holds, what a completed run removes from
//! it, and the lock that keeps one run to it.
//!
//! Each of these touches only `.kept` and `.part` files under the host folders,
//! and the lock file beside them. A host folder is one directly inside the kept
//! folder whose name is a host [`crate::hosts`] gives to EDGAR; any other folder
//! there is passed over whole. A link is never followed: a host folder or a file
//! that is a link is passed over, so nothing here reaches outside the folder it
//! is handed.

use std::ffi::OsStr;
use std::fs::{self, File, OpenOptions, TryLockError};
use std::io;
use std::path::Path;

use super::file::{self, KEPT, PART};
use super::{Kind, Tally};
use crate::hosts::{self, Upstream};
use crate::ledger::Pass;

/// The lock file's name, inside the kept folder.
const LOCK: &str = "lock";

/// What the host folders of the kept folder at `folder` hold, of each kind:
/// their `.kept` files, the bytes they were received as, and their bytes on
/// disk. A `.part` file is not counted.
pub fn held(folder: &Path) -> io::Result<Tally> {
    let mut tally = Tally::default();
    each_file(folder, &mut |path, name| {
        if !name.ends_with(KEPT) {
            return Ok(());
        }
        let on_disk = fs::symlink_metadata(path)?.len();
        match (file::url_of(folder, path), file::line_of(path)?) {
            (Some(url), Some(line)) => tally.add(Kind::of(&url), line.length, on_disk),
            _ => tally.unreadable += 1,
        }
        Ok(())
    })?;
    Ok(tally)
}

/// Remove from the host folders of the kept folder at `folder` every kept file
/// whose line names a run other than `run`, and every `.part` file, and give how
/// many were removed.
///
/// For a run that completed: what is left is what it retrieved. A kept file
/// whose line does not read names no run, so it goes too. Called on a run that
/// stopped, it would remove the earlier copies of every document the run did
/// not reach.
pub fn remove_other_runs(folder: &Path, run: Pass) -> io::Result<u64> {
    let mut removed = 0;
    each_file(folder, &mut |path, name| {
        let goes = if name.ends_with(PART) {
            true
        } else if name.ends_with(KEPT) {
            !matches!(file::line_of(path)?, Some(line) if line.run == run)
        } else {
            false
        };
        if goes {
            fs::remove_file(path)?;
            removed += 1;
        }
        Ok(())
    })?;
    Ok(removed)
}

/// An exclusive lock on `<folder>/lock`, held as long as the file it returns
/// is. A second holder is refused while the first holds it, in this process or
/// another.
pub fn lock(folder: &Path) -> io::Result<File> {
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(folder.join(LOCK))?;
    match file.try_lock() {
        Ok(()) => Ok(file),
        Err(TryLockError::WouldBlock) => Err(io::Error::new(
            io::ErrorKind::WouldBlock,
            "the kept folder is locked: another run holds it",
        )),
        Err(TryLockError::Error(why)) => Err(why),
    }
}

/// Call `visit` with every plain file under the host folders of `folder`, and
/// its name.
fn each_file(
    folder: &Path,
    visit: &mut dyn FnMut(&Path, &str) -> io::Result<()>,
) -> io::Result<()> {
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        if entry.file_type()?.is_dir() && is_host(&entry.file_name()) {
            each_below(&entry.path(), visit)?;
        }
    }
    Ok(())
}

fn is_host(name: &OsStr) -> bool {
    name.to_str().and_then(hosts::source_of) == Some(Upstream::Edgar)
}

fn each_below(dir: &Path, visit: &mut dyn FnMut(&Path, &str) -> io::Result<()>) -> io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let kind = entry.file_type()?;
        let path = entry.path();
        if kind.is_dir() {
            each_below(&path, visit)?;
        } else if kind.is_file()
            && let Some(name) = entry.file_name().to_str()
        {
            visit(&path, name)?;
        }
    }
    Ok(())
}
