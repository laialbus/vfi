//! Whether a place the engine is handed stands outside the repository it was
//! built from. A store, a journal, a kept folder and a spent record are kept
//! outside it, in a folder beside it, so a path whose real place is inside
//! is refused before anything is opened or made there:
//! `docs/adr/where-the-shell-keeps-the-key-and-learns-its-paths.md`, item 6.
//! The pass tool and the shell's door both ask here, and the words of the
//! refusal are written here alone.
//!
//! A path's real place is where the operating system resolves it to, every
//! link followed. Where the path, or folders above it, are not there yet,
//! the nearest folder that is there is resolved and the rest is taken as
//! written beneath it, and a link to nothing is followed by hand to where
//! its target would stand. So a place a later call would make is answered
//! for, and nothing is made or opened to answer. A path that cannot be
//! resolved even so is refused, since it cannot be shown to stand outside.

use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// The most links to nothing followed for one path, so that links to one
/// another end. It is the count of links Linux follows in one path, from
/// `MAXSYMLINKS` in its `include/linux/namei.h`.
const LINKS_FOLLOWED_AT_MOST: u32 = 40;

/// The repository this engine was built from, as the operating system
/// resolves it.
#[derive(Debug)]
pub struct Repository {
    real: PathBuf,
}

/// Why a path was not shown to stand outside the repository.
#[derive(Debug)]
pub enum Misplaced {
    /// The repository is not where the engine was built from, so nothing can
    /// be compared with it.
    NoRepository { built: PathBuf, why: io::Error },
    /// The path has no real place that can be worked out.
    Unresolved {
        what: Box<str>,
        path: PathBuf,
        why: io::Error,
    },
    /// The path's real place is the repository or is inside it.
    Inside {
        what: Box<str>,
        path: PathBuf,
        repository: PathBuf,
    },
}

impl Repository {
    /// Two folders above this crate's manifest, where the build found it.
    pub fn built_from() -> Result<Self, Misplaced> {
        let built = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..");
        match fs::canonicalize(&built) {
            Ok(real) => Ok(Repository { real }),
            Err(why) => Err(Misplaced::NoRepository { built, why }),
        }
    }

    /// The real place of `path`, where that is outside the repository.
    ///
    /// `what` names what stands at `path`, such as `store`, for the words of
    /// a refusal. Nothing is opened or made, at `path` or above it.
    pub fn outside(&self, what: &str, path: &Path) -> Result<PathBuf, Misplaced> {
        let real =
            real_place(path, LINKS_FOLLOWED_AT_MOST).map_err(|why| Misplaced::Unresolved {
                what: what.into(),
                path: path.to_owned(),
                why,
            })?;
        if real.starts_with(&self.real) {
            return Err(Misplaced::Inside {
                what: what.into(),
                path: path.to_owned(),
                repository: self.real.clone(),
            });
        }
        Ok(real)
    }
}

/// Where `path` really is, or would be once it is made.
fn real_place(path: &Path, links_left: u32) -> io::Result<PathBuf> {
    let unresolved = match fs::canonicalize(path) {
        Ok(real) => return Ok(real),
        Err(why) => why,
    };
    let Some(folder) = path.parent() else {
        return Err(unresolved);
    };
    let folder = match folder.as_os_str().is_empty() {
        true => Path::new("."),
        false => folder,
    };
    // A file made through a link to nothing is made where the link points,
    // so that is the place to judge.
    if let Ok(target) = fs::read_link(path) {
        return match links_left.checked_sub(1) {
            Some(left) => real_place(&folder.join(target), left),
            None => Err(unresolved),
        };
    }
    // A path that ends in `..` beneath a folder that is not there names no
    // place the operating system would resolve.
    match path.file_name() {
        Some(name) => Ok(real_place(folder, links_left)?.join(name)),
        None => Err(unresolved),
    }
}

impl fmt::Display for Misplaced {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Misplaced::NoRepository { built, why } => write!(
                out,
                "the repository this engine was built from is not at {} ({why}), so no path can \
                 be checked against it",
                built.display()
            ),
            Misplaced::Unresolved { what, path, why } => write!(
                out,
                "the {what} at {} has no real place that can be worked out ({why}), so it \
                 cannot be shown to stand outside the repository",
                path.display()
            ),
            Misplaced::Inside {
                what,
                path,
                repository,
            } => write!(
                out,
                "the {what} at {} is inside the repository at {}. It is kept outside it, in a \
                 folder beside it",
                path.display(),
                repository.display()
            ),
        }
    }
}

impl std::error::Error for Misplaced {}
