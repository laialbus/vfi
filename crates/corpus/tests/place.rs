//! Whether a path's real place is outside the repository this crate was
//! built from, as `vfi_corpus::Repository` answers the pass tool and the
//! shell's door.
//!
//! Every folder and link a test makes stands under the machine's folder for
//! temporary files and is removed when the test ends. Nothing is made inside
//! the repository: each place named inside it is one where nothing stands,
//! and each test says nothing stands there after.

use std::path::{Path, PathBuf};
use std::{env, fs, process};

use vfi_corpus::{Misplaced, Repository};

/// A name nothing in the repository has.
const NOTHING_HERE: &str = "vfi-place-test-nothing-stands-here";

/// The repository as this test finds it, apart from how the library does.
fn repository() -> PathBuf {
    fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
        .expect("the repository is there")
}

fn built_from() -> Repository {
    Repository::built_from().expect("the repository is where the crate was built from")
}

/// A folder of a test's own, outside the repository, removed when dropped.
struct Scratch {
    /// The folder as the operating system resolves it.
    dir: PathBuf,
}

impl Scratch {
    fn new(test: &str) -> Self {
        let dir = env::temp_dir()
            .join("vfi-corpus-place")
            .join(format!("{}-{test}", process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("the test's own folder can be made");
        let dir = fs::canonicalize(&dir).expect("the test's own folder is there");
        assert!(
            !dir.starts_with(repository()),
            "the folder for temporary files stands inside the repository, so no test here can \
             hand a place outside it"
        );
        Scratch { dir }
    }

    fn at(&self, below: &str) -> PathBuf {
        self.dir.join(below)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

fn is_inside(answer: &Result<PathBuf, Misplaced>) -> bool {
    matches!(answer, Err(Misplaced::Inside { .. }))
}

fn nothing_was_made_in_the_repository() -> bool {
    fs::symlink_metadata(repository().join(NOTHING_HERE)).is_err()
}

#[test]
fn a_place_outside_the_repository_is_handed_back_as_its_real_place() {
    let scratch = Scratch::new("outside");
    let file = scratch.at("a-file");
    fs::write(&file, "an invented file").expect("written");

    for path in [scratch.dir.clone(), file, scratch.at("no-file-yet")] {
        let real = built_from()
            .outside("store", &path)
            .expect("a place outside the repository is no refusal");
        assert_eq!(real, path);
    }
    assert!(!scratch.at("no-file-yet").exists());
}

#[test]
fn a_place_inside_the_repository_is_refused_in_words_that_name_it_and_the_repository() {
    let inside = repository().join(NOTHING_HERE);

    for what in ["store", "journal", "kept folder"] {
        let refused = built_from()
            .outside(what, &inside)
            .expect_err("a place inside the repository is refused");
        assert_eq!(
            refused.to_string(),
            format!(
                "the {what} at {} is inside the repository at {}. It is kept outside it, in a \
                 folder beside it",
                inside.display(),
                repository().display()
            )
        );
        assert!(matches!(refused, Misplaced::Inside { .. }));
    }
    assert!(nothing_was_made_in_the_repository());
}

#[test]
fn a_file_that_stands_inside_the_repository_is_refused() {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
    assert!(manifest.is_file());

    assert!(is_inside(&built_from().outside("store", &manifest)));
}

#[test]
fn the_repository_s_own_top_folder_is_refused_however_it_is_spelled() {
    let spelled = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..");

    for top in [repository(), spelled] {
        assert!(
            is_inside(&built_from().outside("kept folder", &top)),
            "{}",
            top.display()
        );
    }
}

#[test]
fn a_place_not_yet_made_is_answered_for_and_nothing_is_made() {
    let scratch = Scratch::new("not-yet-made");

    let inside = repository()
        .join(NOTHING_HERE)
        .join("a-folder-not-made")
        .join("store");
    assert!(is_inside(&built_from().outside("store", &inside)));
    assert!(nothing_was_made_in_the_repository());

    let outside = scratch
        .at("a-folder-not-made")
        .join("another")
        .join("store");
    assert_eq!(
        built_from()
            .outside("store", &outside)
            .expect("a place not yet made outside the repository is no refusal"),
        outside
    );
    assert!(!scratch.at("a-folder-not-made").exists());
}

#[test]
fn a_path_is_judged_where_it_ends_and_not_as_it_is_spelled() {
    let scratch = Scratch::new("spelled");
    fs::create_dir(scratch.at("a-folder")).expect("made");

    let climbs_in = repository().join("crates").join("..").join(NOTHING_HERE);
    assert!(is_inside(&built_from().outside("store", &climbs_in)));
    assert!(nothing_was_made_in_the_repository());

    let stays_out = scratch.at("a-folder").join("..").join("store");
    assert_eq!(
        built_from()
            .outside("store", &stays_out)
            .expect("a path that ends outside the repository is no refusal"),
        scratch.at("store")
    );
}

#[cfg(unix)]
#[test]
fn a_folder_that_is_a_link_into_the_repository_is_refused() {
    let scratch = Scratch::new("link");
    let to_the_top = scratch.at("to-the-top");
    let to_a_folder = scratch.at("to-a-folder");
    std::os::unix::fs::symlink(repository(), &to_the_top).expect("a link can be made");
    std::os::unix::fs::symlink(repository().join("crates"), &to_a_folder)
        .expect("a link can be made");

    for path in [
        to_the_top.clone(),
        to_the_top.join(NOTHING_HERE),
        to_the_top.join(NOTHING_HERE).join("deeper").join("store"),
        to_a_folder.clone(),
        to_a_folder.join(NOTHING_HERE),
    ] {
        let answer = built_from().outside("store", &path);
        assert!(is_inside(&answer), "{}: {answer:?}", path.display());
    }
    assert!(nothing_was_made_in_the_repository());
    assert!(fs::symlink_metadata(repository().join("crates").join(NOTHING_HERE)).is_err());
}

#[cfg(unix)]
#[test]
fn a_link_to_a_place_not_yet_made_is_judged_where_it_points() {
    let scratch = Scratch::new("link-to-nothing");
    let into = scratch.at("into");
    let twice = scratch.at("twice");
    let elsewhere = scratch.at("elsewhere");
    std::os::unix::fs::symlink(repository().join(NOTHING_HERE), &into).expect("a link can be made");
    std::os::unix::fs::symlink("into", &twice).expect("a link can be made");
    std::os::unix::fs::symlink("not-made", &elsewhere).expect("a link can be made");

    let below_twice = twice.join("a-folder-not-made").join("store");
    for path in [into.clone(), into.join("store"), twice, below_twice] {
        let answer = built_from().outside("journal", &path);
        assert!(is_inside(&answer), "{}: {answer:?}", path.display());
    }
    assert!(nothing_was_made_in_the_repository());

    assert_eq!(
        built_from()
            .outside("journal", &elsewhere)
            .expect("a link to nothing outside the repository is no refusal"),
        scratch.at("not-made")
    );
    assert!(!scratch.at("not-made").exists());
}

#[cfg(unix)]
#[test]
fn a_path_with_no_real_place_is_refused_and_says_so() {
    let scratch = Scratch::new("no-real-place");
    let one = scratch.at("one");
    let other = scratch.at("other");
    std::os::unix::fs::symlink("other", &one).expect("a link can be made");
    std::os::unix::fs::symlink("one", &other).expect("a link can be made");
    let past_nothing = scratch.at("not-made").join("..").join("store");

    for path in [one, past_nothing, PathBuf::new()] {
        let refused = built_from()
            .outside("store", &path)
            .expect_err("a path with no real place is refused");
        assert!(
            matches!(refused, Misplaced::Unresolved { .. }),
            "{refused:?}"
        );
        let words = refused.to_string();
        assert!(
            words.starts_with(&format!(
                "the store at {} has no real place",
                path.display()
            )),
            "{words}"
        );
        assert!(
            words.ends_with("so it cannot be shown to stand outside the repository"),
            "{words}"
        );
    }
    assert!(!scratch.at("not-made").exists());
}
