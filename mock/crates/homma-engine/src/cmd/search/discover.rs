//! Which indexes the workspace holds, and what each is called.
//!
//! The content repository's corpora are the corpus config files it tracks, each naming its own index
//! or taking the default beside it. A member's index is under its own git directory, asked where
//! `[search]` says the members are, and where a question names it.

use std::cell::OnceCell;
use std::path::{Component, Path, PathBuf};

use anyhow::{Context, Result, anyhow};
use homma_api::SearchConfig;
use homma_api::path::RelPath;
use homma_core::Config;

use crate::cmd::util;

/// One index the question can be put to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place {
    /// What its hits are shown under.
    pub name:  String,
    /// The index file.
    pub index: PathBuf,
    /// Why it is not asked at all, where finding it already failed.
    pub shut:  Option<String>,
    /// What was found wrong on the way to it that still left it askable.
    pub notes: Vec<String>,
    /// The command that builds its index, with where it runs, where that is known.
    pub build: Option<String>,
}

impl Place {
    /// A place asked at `index`, with nothing said about it.
    #[must_use]
    pub const fn at(name: String, index: PathBuf) -> Self {
        Self {
            name,
            index,
            shut: None,
            notes: Vec::new(),
            build: None,
        }
    }

    /// The same place, its index built by `build`.
    #[must_use]
    pub fn built_by(self, build: String) -> Self {
        Self {
            build: Some(build),
            ..self
        }
    }
}

/// A build command said with where it runs.
fn run_in(command: &str, dir: &Path) -> String {
    format!("`{command}` in {}", dir.display())
}

/// The `[search]` table, with its defaults where it is absent, and the members asked as well where
/// `members` says so for this one run, whatever the table says.
///
/// # Errors
/// A table that does not read as one.
pub fn search_config(cfg: &Config, members: bool) -> Result<SearchConfig> {
    let mut read: SearchConfig = match &cfg.search {
        Some(v) => v.clone().try_into().context("reading `[search]`")?,
        None => SearchConfig::default(),
    };
    read.members |= members;
    super::preset::check_declared(&read)?;
    Ok(read)
}

/// Every index of the workspace: the corpora of the content repository at `root`, named by
/// `content` and the directory below it, then each member's in the order given where `members` is
/// set or the question names any index in `named`, built or not, so one that is not is a line
/// saying so. Naming an index is asking for it, so a name that is a member's reaches it without
/// `members`, and the members are all there for the refusal of a name no index carries to list.
///
/// # Errors
/// Git's words where the content repository's files cannot be listed.
pub fn places(
    root: &Path,
    content: &str,
    search: &SearchConfig,
    members: impl IntoIterator<Item = (String, PathBuf)>,
    named: &[String],
) -> Result<Vec<Place>> {
    let mut out = corpora(root, content, search)?;
    if search.members || !named.is_empty() {
        for (name, dir) in members {
            let build = run_in(&search.member_build, &dir);
            out.push(match member_index(&dir, search) {
                Ok(index) => Place::at(name, index).built_by(build),
                Err(why) => {
                    Place {
                        shut: Some(why),
                        ..Place::at(name, dir)
                    }
                },
            });
        }
    }
    Ok(out)
}

/// [`places`] of the workspace at `root` whose manifest is `cfg`, by the names a question gives.
pub fn of_workspace<'w>(
    cfg: &'w Config,
    root: &'w Path,
    content: &'w str,
    search: &'w SearchConfig,
) -> impl Fn(&[String]) -> Result<Vec<Place>> + 'w {
    move |named| {
        let members = cfg.repos.iter().map(|(name, entry)| {
            (
                name.clone(),
                util::resolve_local_path(&cfg.workspace.path, &entry.local_path),
            )
        });
        places(root, content, search, members, named)
    }
}

/// The places a question names, or every one where it names none.
///
/// # Errors
/// A name no place carries, with the names there are.
pub fn narrowed(places: Vec<Place>, only: &[String]) -> Result<Vec<Place>> {
    if only.is_empty() {
        return Ok(places);
    }
    if let Some(unknown) = only.iter().find(|n| !places.iter().any(|p| &&p.name == n)) {
        let known: Vec<&str> = places.iter().map(|p| p.name.as_str()).collect();
        return Err(anyhow!(
            "no index is named `{unknown}`; the indexes are: {}",
            known.join(", ")
        ));
    }
    Ok(places
        .into_iter()
        .filter(|p| only.contains(&p.name))
        .collect())
}

/// The directory of each corpus among `places`, under `root`, by the last part of its name as a step of
/// a citation writes it. The content repository's own is no corpus below it.
pub fn corpus_dirs(root: &Path, content: &str, places: &[Place]) -> Vec<(String, PathBuf)> {
    places
        .iter()
        .filter_map(|p| p.name.strip_prefix(content)?.strip_prefix('/'))
        .filter_map(|dir| {
            let last = dir.rsplit('/').next()?;
            Some((super::cite::folded(last), root.join(dir)))
        })
        .collect()
}

/// The corpus config files the content repository tracks, as corpora.
fn corpora(root: &Path, content: &str, search: &SearchConfig) -> Result<Vec<Place>> {
    let wanted = search.corpus_config.as_path();
    let spec = format!(":(glob)**/{}", wanted.display());
    let listed = git(root, &["ls-files", "-z", "--", spec.as_str()])?;
    let mut out = Vec::new();
    let main = OnceCell::new();
    for rel in listed.split('\0').filter(|s| !s.is_empty()) {
        let dir = Path::new(rel).parent().unwrap_or(Path::new(""));
        let name = if dir.as_os_str().is_empty() {
            content.to_string()
        } else {
            format!("{content}/{}", dir.display())
        };
        let mut notes = Vec::new();
        let named = match own_index(&root.join(rel)) {
            Ok(named) => named,
            Err(why) => {
                notes.push(why);
                None
            },
        };
        let index = named.unwrap_or_else(|| search.corpus_index.as_path().to_path_buf());
        // The index is the config's own to place, inside the content repository and nowhere else.
        let place = match RelPath::new(dir.join(&index)).map(|inside| one_name(root, inside)) {
            Ok(inside) => {
                let here = root.join(inside.as_path());
                if !here.exists() {
                    notes.extend(
                        main.get_or_init(|| main_checkout(root))
                            .as_ref()
                            .map(|m| (m, m.join(inside.as_path())))
                            .filter(|(_, there)| there.exists())
                            .map(|(m, there)| built_in_main(m, &there)),
                    );
                }
                Place::at(name, here)
            },
            Err(_) => {
                Place {
                    shut: Some(format!(
                        "`corpus.index = \"{}\"` in {rel} leaves the content repository, so it is \
                         not opened",
                        index.display()
                    )),
                    ..Place::at(name, index)
                }
            },
        };
        out.push(Place {
            notes,
            ..place.built_by(run_in(
                &search.corpus_build,
                &root.join(dir).components().collect::<PathBuf>(),
            ))
        });
    }
    Ok(out)
}

/// The plain name of `inside`, a path under `root`; and `inside` as it is where a part of it before a `..`
/// is a link, since the plain name is then another place.
fn one_name(root: &Path, inside: RelPath) -> RelPath {
    let mut at = root.to_path_buf();
    let mut linked = false;
    for part in inside.as_path().components() {
        if part == Component::ParentDir && linked {
            return inside;
        }
        at.push(part);
        linked |= at.is_symlink();
    }
    inside.plain()
}

/// The checkout the common git directory of `root` belongs to, which is `root` itself where it is
/// the main checkout, or none where the repository has no main checkout, as a bare one has none.
fn main_checkout(root: &Path) -> Option<PathBuf> {
    let common = git(root, &[
        "rev-parse",
        "--path-format=absolute",
        "--git-common-dir",
    ])
    .ok()?;
    let common = PathBuf::from(common.trim());
    if common.file_name()? != ".git" {
        return None;
    }
    common.parent().map(Path::to_path_buf)
}

/// The note a corpus not built in a linked worktree carries where the main checkout `main` holds
/// its index at `there`.
fn built_in_main(main: &Path, there: &Path) -> String {
    format!(
        "a linked worktree of {}: its index is built in that checkout, at {}, so ask there",
        main.display(),
        there.display()
    )
}

/// The index a corpus config names for itself, `corpus.index`, where it names one, or why the
/// config could not be read for it.
fn own_index(config: &Path) -> Result<Option<PathBuf>, String> {
    let unread = |e: &dyn std::fmt::Display| {
        format!(
            "{} does not read ({e}), so its index is the default",
            config.display()
        )
    };
    let text = std::fs::read_to_string(config).map_err(|e| unread(&e))?;
    let value: toml::Value = toml::from_str(&text).map_err(|e| unread(&e))?;
    match value.get("corpus").and_then(|c| c.get("index")) {
        None => Ok(None),
        Some(toml::Value::String(s)) => Ok(Some(PathBuf::from(s))),
        Some(_) => Err(unread(&"`corpus.index` is not a string")),
    }
}

/// Where a member's index is, under its own git directory, or why there is no git directory.
fn member_index(dir: &Path, search: &SearchConfig) -> Result<PathBuf, String> {
    if !dir.is_dir() {
        return Err(format!("no clone at {}", dir.display()));
    }
    let git_dir = git(dir, &["rev-parse", "--absolute-git-dir"]).map_err(|e| e.to_string())?;
    Ok(PathBuf::from(git_dir.trim()).join(search.member_index.as_path()))
}

fn git(dir: &Path, args: &[&str]) -> Result<String> {
    let out = homma_core::release::git::named(dir, args, &[], None)
        .with_context(|| format!("running git in {}", dir.display()))?;
    if !out.ok() {
        return Err(anyhow!(
            "git {} in {}: {}",
            args.join(" "),
            dir.display(),
            out.stderr.trim()
        ));
    }
    Ok(out.stdout)
}

/// What the content repository's corpora are named under: the last segment of `content_repo`
/// without `.git`, or the root's directory where it is unset or means the root itself.
#[must_use]
pub fn content_name(content_repo: Option<&str>, root: &Path) -> String {
    let named = content_repo
        .filter(|c| *c != homma_api::config::LOCAL)
        .and_then(|c| c.trim_end_matches('/').rsplit(['/', ':']).next())
        .map(|s| s.trim_end_matches(".git"))
        .filter(|s| !s.is_empty());
    match named {
        Some(n) => n.to_string(),
        None => {
            root.file_name()
                .map_or_else(String::new, |n| n.to_string_lossy().into_owned())
        },
    }
}

#[cfg(test)]
#[path = "discover_git_tests.rs"]
mod git_tests;
