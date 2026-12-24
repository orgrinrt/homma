//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! A clone's tree and index as a step found them, so a step that writes, stages and is then
//! refused can put both back, and can tell what it changed from what was there.

use std::collections::HashSet;
use std::path::Path;
use std::time::SystemTime;

use super::git::{self, StatusEntry};
use super::run::ReleaseError;

mod before;
mod held;
use before::{Before, Id, id_at, id_of};
use held::{Held, Modes};

/// The status of every file apart, a rename read as the file gone and the file made, and what git
/// ignores, a directory by its own name only where a rule names it.
const EACH_FILE: [&str; 3] = ["--untracked-files=all", "--no-renames", "--ignored=matching"];

/// What git marks a file it does not track with, and one it ignores.
const UNTRACKED: &str = "??";
const IGNORED: &str = "!!";

/// What git marks a file with that the index names as one to be added, and holds nothing of.
const INTENDED: &str = " A";

/// What the index is called where it is named among what is not as it was.
const INDEX: &str = "the index";

/// Something that could not be put back: its path, or what it is, and why where that is known.
type Left = (String, Option<String>);

/// What git said of a clone before a step's first write, and what each file it named held. Nothing
/// was under way in it then, so whatever is later is the step's.
pub struct AsFound<'a> {
    root:    &'a Path,
    /// The commit that was checked out, and the branch.
    head:    (String, Option<String>),
    /// What git goes on with and no commit is held up by, a bisect say, in its word for each.
    unended: Vec<&'static str>,
    /// Every entry of the stash.
    stashes: Vec<String>,
    /// The tree the index held.
    index:   String,
    /// Every file that was changed or new.
    status:  Vec<StatusEntry>,
    /// Every file and directory git ignored, a directory with a slash at its end.
    ignored: Vec<String>,
    /// What tells a file that was there before from one the step made.
    before:  Before,
    /// Every submodule nobody had changed, with the commit it was at.
    subs:    Vec<(String, Held)>,
    /// Every path that is tracked as a submodule and is there.
    linked:  Vec<String>,
    /// Which directory each of those is, and each repository that was held, wherever it is moved to.
    modules: HashSet<Id>,
    /// Every tracked file git was told to pass over a change in.
    passed:  Vec<String>,
    held:    Vec<(String, Held)>,
    /// The mode of every file git tracks and of the directories they and what is held lie in.
    modes:   Modes,
}

impl<'a> AsFound<'a> {
    /// The clone at `root` as it is now, with `beside`, a file git may ignore that the step writes.
    ///
    /// # Errors
    /// Something is under way in it, a merge say, which a commit of the step would end or come in
    /// the middle of; or it could not be read.
    pub fn read(root: &'a Path, beside: Option<&str>) -> Result<Self, ReleaseError> {
        if let Some(what) = git::under_way(root) {
            return Err(ReleaseError::UnderWay(what));
        }
        let start = SystemTime::now();
        let index = git::staged_tree(root)?;
        let (all, unopened) = git::status_whole(root, &EACH_FILE)?;
        if let Some(what) = unopened {
            return Err(ReleaseError::Unopened(what));
        }
        let (ignored, status): (Vec<_>, Vec<_>) = all.into_iter().partition(|e| e.xy == IGNORED);
        let ignored: Vec<String> = ignored.into_iter().map(|e| e.path).collect();
        // an edit git is told to pass over is listed nowhere, so those files are held as well
        let passed = git::passed_over(root, &[])?;
        let listed = status.iter().map(|e| &e.path);
        let mut held = Vec::new();
        for path in listed.chain(&passed) {
            held.push((path.clone(), Held::at(&root.join(path))?));
        }
        let tracked = git::tracked(root, &[])?;
        let modes = Modes::read(root, tracked.iter(), held.iter().map(|(path, _)| path));
        if let Some(path) = beside {
            // a link is written through, so what it names is what is held
            let at = root.join(path).canonicalize()?;
            // by its path in the clone, which is how anything else asks for it
            let within = at.strip_prefix(root.canonicalize()?).unwrap_or(&at);
            held.push((within.to_string_lossy().into_owned(), Held::at(&at)?));
        }
        let by_git = tracked.iter().filter_map(|path| id_at(&root.join(path)));
        let files = held.iter().filter_map(|(_, was)| was.id());
        let paths = held.iter().map(|(path, _)| path).chain(&tracked);
        let named = paths.map(|path| root.join(path)).chain(modes.paths(root));
        let before = Before::since(start, root, by_git.chain(files), named);
        let mut subs = Vec::new();
        let mut linked = Vec::new();
        // a repository git listed may be moved as a file it listed may
        let of_dir = |path: &String| {
            let there = root.join(path).symlink_metadata().ok()?;
            there.is_dir().then(|| id_of(&there)).flatten()
        };
        let mut modules: HashSet<Id> = held.iter().filter_map(|(path, _)| of_dir(path)).collect();
        for path in tracked {
            let at = root.join(&path);
            if !at.is_dir() {
                continue;
            }
            modules.extend(at.symlink_metadata().ok().as_ref().and_then(id_of));
            linked.push(path.clone());
            if at.join(".git").exists() && !held.iter().any(|(held, _)| *held == path) {
                subs.push((path, Held::at(&at)?));
            }
        }
        Ok(Self {
            root,
            head: checked_out(root)?,
            unended: git::unended(root),
            stashes: git::stashes(root)?,
            index,
            status,
            passed,
            before,
            ignored,
            subs,
            linked,
            modules,
            held,
            modes,
        })
    }

    /// The index brought back to what it held, what is set on an entry the step left alone kept. A
    /// file that is not there now cannot be named as one to be added.
    pub fn set_index(&self) -> Result<(), ReleaseError> {
        git::set_index(self.root, &self.index)?;
        // the tree of an index holds nothing of an entry that is only meant to be added
        let intended: Vec<String> = self
            .status
            .iter()
            .filter(|e| e.xy == INTENDED && self.root.join(&e.path).symlink_metadata().is_ok())
            .map(|e| git::literal(&e.path))
            .collect();
        if intended.is_empty() {
            return Ok(());
        }
        let intended: Vec<&str> = intended.iter().map(String::as_str).collect();
        Ok(git::intend_to_add(self.root, &intended)?)
    }

    /// The files that are changed or new now and were not when this was read, none git ignored or was
    /// told to pass over then among them.
    pub fn changed_since(&self) -> Result<Vec<String>, ReleaseError> {
        Ok(self.gained()?.into_iter().map(|e| e.path).collect())
    }

    /// `done` as it is where the step went through; where it was refused, the refusal once the tree
    /// is put back, with what could not be that the refusal does not say itself.
    pub fn unless<T>(&self, done: Result<T, ReleaseError>) -> Result<T, ReleaseError> {
        done.map_err(|refusal| {
            let mut left = self.put_back();
            if let ReleaseError::PreReleaseLeft {
                left: said,
                ..
            } = &refusal
            {
                left.retain(|(what, _)| what != said);
            }
            let taken = self.before.taken_away();
            if left.is_empty() && taken.is_empty() {
                return refusal;
            }
            let said = |(what, why): Left| {
                match why {
                    Some(why) => format!("{what} ({why})"),
                    None => what,
                }
            };
            ReleaseError::NotAsFound {
                left: left.into_iter().map(said).collect(),
                taken,
                untold: self.before.untold.get(),
                stopped: Box::new(refusal),
            }
        })
    }

    /// How the commit checked out moved since this was read, or none where it did not.
    pub fn moved(&self) -> Result<Option<String>, ReleaseError> {
        let now = checked_out(self.root)?;
        let named = |(sha, branch): &(String, Option<String>)| {
            format!("{sha} on {}", branch.as_deref().unwrap_or("no branch"))
        };
        Ok((now != self.head).then(|| {
            // a reset where another branch is checked out would take the commit off that one
            let back = match &self.head {
                (_, branch) if *branch == now.1 => format!("reset --soft {}", self.head.0),
                (_, Some(branch)) => format!("switch {branch}"),
                (sha, None) => format!("switch --detach {sha}"),
            };
            format!(
                "the commit checked out was {} and is {}; `git {back}` goes back",
                named(&self.head),
                named(&now),
            )
        }))
    }

    /// What the step left that no commit of it can be made over, or none: a thing under way, but for
    /// a revert, which git commits over as over any change to files; a file in conflict; or one that
    /// was there before and is new to git, which the commit would publish.
    pub fn left_open(&self) -> Result<Option<String>, ReleaseError> {
        let begun = git::all_under_way(self.root);
        if let Some(what) = begun.into_iter().find(|what| *what != git::REVERT) {
            return Ok(Some(under_way(what)));
        }
        if let Some(file) = git::in_conflict(self.root, &[])?.first() {
            return Ok(Some(format!(
                "{file} is in conflict, and was not added since"
            )));
        }
        let gained = self.gained()?;
        // a directory of its own, and no link to one
        let is_dir = |path: &str| {
            let there = self
                .root
                .join(path.trim_end_matches('/'))
                .symlink_metadata();
            there.is_ok_and(|there| there.is_dir())
        };
        // what git ignored or was held is not committed, staged by the command or not: it is asked for
        // as git lists it once the index is set back, a directory by its name with a slash after it
        let as_it_was = |path: &str| {
            let name = path.trim_end_matches('/');
            let listed = if is_dir(path) { format!("{name}/") } else { name.to_string() };
            self.ignored(&listed) || self.holds(&listed)
        };
        let is_new =
            |e: &&StatusEntry| (e.xy == UNTRACKED || e.xy.contains('A')) && !as_it_was(&e.path);
        let moved = gained.iter().filter(is_new).find(|e| {
            let at = self.root.join(&e.path);
            self.before.was_there(&at) || self.before.was_directory(&at, &self.modules)
        });
        Ok(moved.map(|e| {
            let would = if is_dir(&e.path) {
                ", and would be committed as a submodule with no address"
            } else {
                "; a copy of it can be committed"
            };
            format!("{} was there before under another name{would}", e.path)
        }))
    }

    /// Whether what is at `path` was held, or lies in a repository of its own that was, which is one
    /// name that ends in a slash.
    fn holds(&self, path: &str) -> bool {
        self.held
            .iter()
            .any(|(held, _)| held == path || (held.ends_with('/') && path.starts_with(held)))
    }

    fn ignored(&self, path: &str) -> bool {
        self.ignored
            .iter()
            .any(|i| path == i || (i.ends_with('/') && path.starts_with(i.as_str())))
    }

    /// What git finds changed or new now.
    fn now(&self) -> Result<Vec<StatusEntry>, ReleaseError> {
        let mut now = git::status_entries(self.root, &EACH_FILE)?;
        now.retain(|e| e.xy != IGNORED);
        Ok(now)
    }

    fn gained(&self) -> Result<Vec<StatusEntry>, ReleaseError> {
        let mut now = self.now()?;
        now.retain(|e| {
            // a tracked file may lie in a directory git ignores
            let ignored = e.xy == UNTRACKED && self.ignored(&e.path);
            !(self.holds(&e.path) || self.passed.contains(&e.path) || ignored)
        });
        Ok(now)
    }

    /// The index and every file as they were, and what could not be brought there, each named: one
    /// that fails does not keep the rest from being put back. Only a file git does not track that
    /// it neither listed nor ignored before is taken away.
    fn put_back(&self) -> Vec<Left> {
        let mut left: Vec<Left> = Vec::new();
        let mut tried = |what: &str, done: Result<(), ReleaseError>| {
            if let Err(why) = done {
                let one = (what.to_string(), Some(why.to_string()));
                if !left.contains(&one) {
                    left.push(one);
                }
            }
        };
        let at = |path: &str| self.root.join(path);
        let is_dir = |path: &str| {
            at(path)
                .symlink_metadata()
                .is_ok_and(|there| there.is_dir())
        };
        for what in git::all_under_way(self.root) {
            let forgotten = git::forget_begun(self.root, what);
            tried(&under_way(what), forgotten.map_err(ReleaseError::from));
        }
        let (shut, others) = self.modes.open_dirs(self.root, &self.before);
        for (dir, why) in shut {
            tried(&dir, Err(why));
        }
        // every text is on the disk beside its place before anything is taken away
        for (path, was) in &self.held {
            was.save(&at(path), &self.before);
        }
        for (dir, why) in self.modes.make_dirs(self.root, &self.before) {
            tried(&dir, Err(why));
        }
        // each that goes back frees the room of its text beside, for those whose text did not fit;
        // of these the one that grows least goes first, so all fit that do so in the end
        let (mut short, saved): (Vec<_>, Vec<_>) = self
            .held
            .iter()
            .partition(|(path, _)| self.before.is_unsaved(&at(path)));
        for (path, was) in saved {
            tried(path, was.put_at(&at(path), &self.before));
        }
        short.sort_by_key(|(path, was)| was.grows(&at(path)));
        for (path, was) in short {
            self.before.again(&at(path));
            tried(path, was.put_at(&at(path), &self.before));
        }
        // after the files, since an entry that is meant to be added is made of one that is there
        tried(INDEX, self.set_index());
        // a file git ignored is told by rules that may be in a tracked file, so those go first
        match self.gained() {
            Ok(changed) => {
                let mut tracked = Vec::new();
                for e in &changed {
                    if e.xy == UNTRACKED || e.xy.ends_with(' ') {
                        continue;
                    }
                    if let Err(why) = self.before.way_to(&at(&e.path)) {
                        tried(&e.path, Err(why));
                        continue;
                    }
                    // git writes over whatever lies there, a whole directory too
                    let covers = is_dir(&e.path) && !self.linked.contains(&e.path);
                    let there = at(&e.path);
                    // one of two names goes here, so that the other is seen to be the last
                    let older = self.before.was_there(&there)
                        || self.before.holds(&there)
                        || self.before.is_unsure(&there);
                    if covers || older {
                        if let Err(why) = self.before.cleared(&at(&e.path)) {
                            tried(&e.path, Err(why));
                            continue;
                        }
                    }
                    tracked.push(e.path.as_str());
                }
                if self.write_tracked(&tracked).is_err() {
                    // one that git cannot be asked for by name fails them all
                    for path in tracked {
                        tried(path, self.write_tracked(&[path]));
                    }
                }
            },
            Err(why) => tried("the files git tracks", Err(why)),
        }
        match self.gained() {
            Ok(made) => {
                for made in made.iter().filter(|e| e.xy == UNTRACKED) {
                    tried(&made.path, self.before.gone_new(&at(&made.path)));
                }
            },
            Err(why) => tried("the files the step made", Err(why)),
        }
        for (path, was) in &self.subs {
            tried(path, was.put_at(&at(path), &self.before));
        }
        for what in git::unended(self.root) {
            if !self.unended.contains(&what) {
                let forgotten = git::forget_begun(self.root, what);
                tried(&under_way(what), forgotten.map_err(ReleaseError::from));
            }
        }
        for (path, why) in self.modes.put_back(self.root, &self.before, &others) {
            tried(&path, Err(why));
        }
        match self.differs() {
            Ok(differs) => {
                for what in differs {
                    if !left.iter().any(|(named, _)| *named == what) {
                        left.push((what, None));
                    }
                }
            },
            Err(why) => left.push(("what git says of the tree".into(), Some(why.to_string()))),
        }
        left
    }

    /// Everything that does not read as it did: each path, the index and the commit checked out.
    fn differs(&self) -> Result<Vec<String>, ReleaseError> {
        let now = self.now()?;
        let apart = |one: &[StatusEntry], other: &[StatusEntry]| -> Vec<String> {
            one.iter()
                .filter(|e| !other.contains(e))
                .map(|e| e.path.clone())
                .collect()
        };
        let mut out = [apart(&now, &self.status), apart(&self.status, &now)].concat();
        out.dedup();
        if git::staged_tree(self.root)? != self.index {
            out.push(INDEX.to_string());
        }
        let passed = git::passed_over(self.root, &[])?;
        for path in self.passed.iter().filter(|p| !passed.contains(p)) {
            out.push(format!("{path}, which git no longer is told to pass over"));
        }
        let unended = git::unended(self.root).into_iter();
        let begun = git::all_under_way(self.root)
            .into_iter()
            .chain(unended.filter(|what| !self.unended.contains(what)));
        out.extend(begun.map(under_way));
        let stashes = git::stashes(self.root)?;
        if stashes.iter().any(|one| !self.stashes.contains(one)) {
            out.push("a stash that was not there".to_string());
        }
        for gone in self.stashes.iter().filter(|one| !stashes.contains(one)) {
            out.push(format!("a stash that was there and is not, {gone}"));
        }
        out.extend(self.moved()?);
        Ok(out)
    }

    /// The tracked files at `paths` written as the index holds them.
    fn write_tracked(&self, paths: &[&str]) -> Result<(), ReleaseError> {
        if paths.is_empty() {
            return Ok(());
        }
        let specs: Vec<String> = paths.iter().map(|p| git::literal(p)).collect();
        let specs: Vec<&str> = specs.iter().map(String::as_str).collect();
        Ok(git::from_index(self.root, &specs)?)
    }
}

/// What `what`, which git calls something begun, is said as.
fn under_way(what: &str) -> String {
    format!("a {what} is under way that was not")
}

/// The commit checked out at `root`, and the branch it is on.
fn checked_out(root: &Path) -> Result<(String, Option<String>), ReleaseError> {
    Ok((git::head(root)?, git::current_branch(root)?))
}

#[cfg(test)]
#[path = "full_disk_tests.rs"]
mod full_disk;
