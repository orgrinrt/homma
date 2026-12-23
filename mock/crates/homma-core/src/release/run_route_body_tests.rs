//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! The body of a forge release as a route that is run is handed it: a file, whatever its length.

use super::*;
use crate::release::gate::Real;

/// Runs the script at its path as the route is run, through `sh`, so no file written a moment ago
/// is started itself.
struct Scripted;

impl Runner for Scripted {
    fn run(
        &self,
        cwd: &Path,
        program: &str,
        args: &[&str],
        env: &[(&str, &str)],
    ) -> Result<sh::Output, sh::Spawn> {
        Real.run(cwd, "sh", &[&[program], args].concat(), env)
    }
}

/// A route that keeps what it was handed in its own directory and ends with `status`.
fn route(status: u8) -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    let script = format!(
        "here=$(dirname \"$0\")\necho \"$#\" > \"$here/count\"\necho \"$4\" > \"$here/at\"\ncp \"$4\" \"$here/body\"\ngit status --porcelain > \"$here/status\"\necho 'as asked' >&2\nexit {status}\n"
    );
    std::fs::write(d.path().join("route"), script).unwrap();
    d
}

fn release_of(f: &Fixture, route: &Path, body: &str) -> Result<(), ReleaseError> {
    let route = route.join("route");
    let by = ByRoute {
        route:  &route,
        runner: &Scripted,
    };
    by.release(f.root(), "v0.1.1", &"0.1.1".parse().unwrap(), body)
}

#[test]
fn a_body_no_variable_can_hold_reaches_the_route_whole_and_leaves_nothing() {
    // Mutation: the body as one string of the environment, which the kernel starts no program
    // with past 131072 bytes; or a file left in the clone.
    let f = Fixture::new();
    let body = "- feat: a line of a long release\n".repeat(20_000);
    for status in [0, 1] {
        let d = route(status);
        let done = release_of(&f, d.path(), &body);
        let kept = |name: &str| std::fs::read_to_string(d.path().join(name)).unwrap();
        assert_eq!(kept("count"), "4\n");
        assert!(kept("body") == body, "the body is whole");
        let at = kept("at");
        let at = Path::new(at.trim_end());
        assert!(at.is_absolute() && !at.exists(), "{at:?}");
        assert_eq!(
            kept("status"),
            "",
            "no status lists the file while it is there"
        );
        match done {
            Ok(()) => assert_eq!(status, 0),
            Err(e) => assert_eq!((status, e.to_string().as_str()), (1, "as asked")),
        }
    }
}

#[test]
fn a_file_already_where_the_body_goes_is_refused_and_not_written() {
    // Mutation: a file opened where one is written through a link somebody left there.
    let f = Fixture::new();
    let d = route(0);
    release_of(&f, d.path(), "a body\n").unwrap();
    let at = std::fs::read_to_string(d.path().join("at")).unwrap();
    let at = Path::new(at.trim_end());
    let theirs = d.path().join("theirs");
    std::fs::write(&theirs, "theirs").unwrap();
    std::os::unix::fs::symlink(&theirs, at).unwrap();
    std::fs::remove_file(d.path().join("body")).unwrap();
    let said = release_of(&f, d.path(), "a body\n")
        .unwrap_err()
        .to_string();
    assert!(said.contains(at.to_str().unwrap()), "{said}");
    assert_eq!(std::fs::read_to_string(&theirs).unwrap(), "theirs");
    assert!(!d.path().join("body").exists(), "the route was not asked");
    assert!(at.is_symlink(), "what was there is left");
}
