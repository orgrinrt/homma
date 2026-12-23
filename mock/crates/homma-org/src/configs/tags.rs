//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What a tag directory's name says: which ecosystems, and how hard a rule.
//!
//! Both come off the directory the template sits in, so adding a config is
//! dropping a file into a directory rather than editing this crate. The
//! directory name is one or more tags joined with `+`, and a tag is an
//! ecosystem with an optional severity suffix.
//!
//! ```text
//! .shared/configs/rust_required/deny.toml
//! .shared/configs/rust_nightly_required/rustfmt.toml
//! .shared/configs/rust_network_required/deny.toml
//! .shared/configs/any_suggested+deno/some-editor-config
//! ```

use super::ecosystems::{ECOSYSTEMS_FILE, Ecosystems};

/// How hard a rule a template is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    /// Reported, and nothing more. What a config ships as while it is reaching
    /// every repo that wants it.
    Suggested,
    /// A repo in the ecosystem and missing this is refused.
    Required,
}

impl Severity {
    /// The suffixes a tag may end in.
    ///
    /// Ordered rather than a match because [`Tag::parse`] strips a suffix
    /// before deciding what is left, and it needs the set to iterate.
    const SUFFIXES: [(&'static str, Self); 2] =
        [("_required", Self::Required), ("_suggested", Self::Suggested)];

    /// What a bare ecosystem name means.
    ///
    /// Required, because the ordinary case is a config every repo in the set
    /// must have, and the shorter spelling should be the ordinary case.
    pub const fn default_for_a_bare_name() -> Self {
        Self::Required
    }

    /// Whether the text ends as a severity does, so that a tag of it would
    /// lose its ending.
    pub fn ends(text: &str) -> bool {
        Self::SUFFIXES
            .iter()
            .any(|(suffix, _)| text.ends_with(suffix))
    }

    /// The word for it, in a line and in a document alike.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Required => "required",
            Self::Suggested => "suggested",
        }
    }
}

impl std::fmt::Display for Severity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

/// One ecosystem, by the name of its row, at one severity.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tag {
    pub ecosystem: String,
    pub severity:  Severity,
}

/// A tag naming an ecosystem that has no row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownTag(pub String);

impl std::fmt::Display for UnknownTag {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "`{}` names no ecosystem; one is a row of {}/{ECOSYSTEMS_FILE}",
            self.0,
            super::CONFIGS_DIR
        )
    }
}

impl Tag {
    /// Parse one tag, `<ecosystem>` or `<ecosystem>_<severity>`.
    ///
    /// The severity suffix is stripped first and what is left has to have a
    /// row. That order is load-bearing rather than incidental: an ecosystem
    /// name may itself contain the separator, so reading up to the first `_`
    /// would split `rust_nightly_required` into `rust` and something
    /// unparseable, and silently hand a nightly-only config to every Rust repo.
    pub fn parse(text: &str, rows: &Ecosystems) -> Result<Self, UnknownTag> {
        let (name, severity) = Severity::SUFFIXES
            .iter()
            .find_map(|(suffix, severity)| Some((text.strip_suffix(suffix)?, *severity)))
            .unwrap_or((text, Severity::default_for_a_bare_name()));
        if !rows.has_row(name) {
            return Err(UnknownTag(text.to_string()));
        }
        Ok(Self {
            ecosystem: name.to_string(),
            severity,
        })
    }

    /// Parse a whole directory name, several tags joined with `+`.
    ///
    /// One ecosystem twice is refused rather than resolved. Two severities for
    /// one set of repos is a contradiction, and picking either would be this
    /// deciding something the person who wrote the directory name did not.
    pub fn parse_dir(name: &str, rows: &Ecosystems) -> Result<Vec<Self>, TagsError> {
        let mut out: Vec<Self> = Vec::new();
        for part in name.split('+') {
            let tag = Tag::parse(part, rows).map_err(TagsError::Unknown)?;
            if out.iter().any(|t| t.ecosystem == tag.ecosystem) {
                return Err(TagsError::Repeated(tag.ecosystem));
            }
            out.push(tag);
        }
        Ok(out)
    }
}

/// A directory name that is not a usable tag list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TagsError {
    /// A part named no ecosystem.
    Unknown(UnknownTag),
    /// One ecosystem appeared twice.
    Repeated(String),
}

impl std::fmt::Display for TagsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unknown(u) => write!(f, "{u}"),
            Self::Repeated(e) => write!(f, "`{e}` is named twice, at two severities"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::ecosystems::tests::ROWS;
    use super::*;

    const NAMES: [&str; 6] = ["any", "rust", "rust_nightly", "rust_network", "deno", "node"];

    fn rows() -> Ecosystems {
        Ecosystems::parse(ROWS).unwrap()
    }

    fn tag(ecosystem: &str, severity: Severity) -> Tag {
        Tag {
            ecosystem: ecosystem.into(),
            severity,
        }
    }

    #[test]
    fn a_bare_ecosystem_name_is_required_and_a_suffix_is_honoured() {
        // `rust_nightly` and `rust_network` among them, whose names hold the
        // separator: reading up to the first `_` would make each of them
        // `rust`, which hands their config to every Rust repo.
        for name in NAMES {
            assert_eq!(Tag::parse(name, &rows()), Ok(tag(name, Severity::Required)));
            for (suffix, severity) in Severity::SUFFIXES {
                let text = format!("{name}{suffix}");
                assert_eq!(Tag::parse(&text, &rows()), Ok(tag(name, severity)));
            }
        }
    }

    #[test]
    fn a_name_that_is_not_an_ecosystem_is_refused_rather_than_guessed() {
        for bad in [
            "",
            "ruby",
            "rust_nightly_urgent",
            "_required",
            "rustx",
            "nightly",
            "any_",
            "RUST",
        ] {
            assert_eq!(
                Tag::parse(bad, &rows()),
                Err(UnknownTag(bad.to_string())),
                "`{bad}` parsed as something"
            );
        }
    }

    #[test]
    fn the_same_name_is_an_ecosystem_where_it_has_a_row_and_nowhere_else() {
        // Mutation: a name this crate knows of its own.
        for name in NAMES {
            let bare = Ecosystems::default();
            assert_eq!(Tag::parse(name, &bare), Err(UnknownTag(name.into())));
        }
        let ruby = Ecosystems::parse("[ruby]\nhas = [\"Gemfile\"]\n").unwrap();
        assert_eq!(
            Tag::parse("ruby_suggested", &ruby),
            Ok(tag("ruby", Severity::Suggested))
        );
    }

    #[test]
    fn the_refusal_of_a_name_says_where_its_row_would_go() {
        let line = UnknownTag("ruby".into()).to_string();
        assert!(line.contains("`ruby`"), "{line}");
        assert!(line.contains(".shared/configs/ecosystems.toml"), "{line}");
    }

    #[test]
    fn a_directory_may_name_several_ecosystems() {
        assert_eq!(
            Tag::parse_dir("rust_required+deno_suggested", &rows()),
            Ok(vec![
                tag("rust", Severity::Required),
                tag("deno", Severity::Suggested)
            ])
        );
    }

    #[test]
    fn one_ecosystem_named_twice_is_refused() {
        // Two severities for one set of repos is a contradiction, and picking
        // either would decide something the author of the name did not. Even
        // spelled identically: a repeat is a mistake either way.
        for twice in ["rust_required+rust_suggested", "rust+rust"] {
            assert_eq!(
                Tag::parse_dir(twice, &rows()),
                Err(TagsError::Repeated("rust".into())),
                "{twice}"
            );
        }
        // The control: two different sets are fine.
        assert!(Tag::parse_dir("rust+deno", &rows()).is_ok());
    }

    #[test]
    fn one_bad_part_fails_the_whole_directory() {
        assert_eq!(
            Tag::parse_dir("rust_required+ruby", &rows()),
            Err(TagsError::Unknown(UnknownTag("ruby".into())))
        );
    }
}
