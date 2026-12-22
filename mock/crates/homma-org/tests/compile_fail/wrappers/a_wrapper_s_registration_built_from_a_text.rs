//! A wrapper's registration is built only by the read of the wrappers homma
//! wrote, each carrying its registrations: never from an event, a matcher and
//! a command a caller hands in. The control is
//! `tests/compile_pass/wrappers/the_read_of_the_wrappers_gives_the_regen_s_set.rs`.

use homma_api::ContainedPath;
use homma_org::surface_keys::Wrappers;

fn from_a_text(dir: &ContainedPath) {
    let read = Wrappers::read(dir, "CLAUDE_PROJECT_DIR");
    let _ = read.registration(
        "PreToolUse",
        "SENTINEL",
        "\"${CLAUDE_PROJECT_DIR}\"/.claude/hooks/a--b.sh SENTINEL",
    );
}

fn main() {
    let _ = from_a_text;
}
