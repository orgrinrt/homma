//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital

use std::os::unix::fs::PermissionsExt;

use super::*;

fn mode(p: &Path) -> u32 {
    std::fs::metadata(p).unwrap().permissions().mode() & 0o777
}

#[test]
fn a_planted_script_holds_its_text_and_mode_in_a_directory_made_for_it() {
    let dir = tempfile::tempdir().unwrap();
    let run = dir.path().join("a/b/run");
    script(&run, "#!/bin/sh\necho 'it ran'\n", 0o755);
    assert_eq!(
        std::fs::read_to_string(&run).unwrap(),
        "#!/bin/sh\necho 'it ran'\n"
    );
    assert_eq!(mode(&run), 0o755);
    let out = Command::new(&run).output().unwrap();
    assert_eq!(String::from_utf8_lossy(&out.stdout), "it ran\n");
}

#[test]
fn a_script_planted_to_stay_unrun_keeps_the_mode_it_was_given() {
    let dir = tempfile::tempdir().unwrap();
    let kept = dir.path().join("kept");
    script(&kept, "x", 0o644);
    assert_eq!(mode(&kept), 0o644);
}

#[test]
fn a_script_that_cannot_be_planted_fails_the_test() {
    // Failing control of the check above: a path under a file is no place to write.
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("file");
    std::fs::write(&file, "").unwrap();
    let res = std::panic::catch_unwind(|| script(&Path::new(&file).join("under"), "x", 0o755));
    assert!(res.is_err());
}

const CHILD: &str = "HOMMA_FIXTURE_TEST_CHILD";

#[test]
fn a_test_run_alone_sees_what_only_its_child_was_given() {
    if let Some(v) = std::env::var_os(CHILD) {
        assert_eq!(v, "given");
        return;
    }
    assert!(std::env::var_os(CHILD).is_none());
    let out = alone(
        module_path!(),
        "a_test_run_alone_sees_what_only_its_child_was_given",
    )
    .env(CHILD, "given")
    .output()
    .unwrap();
    passed(&out);
}

#[test]
fn a_child_whose_test_fails_is_not_passed() {
    if std::env::var_os(CHILD).is_some() {
        panic!("the child fails");
    }
    let out = alone(module_path!(), "a_child_whose_test_fails_is_not_passed")
        .env(CHILD, "1")
        .output()
        .unwrap();
    assert!(std::panic::catch_unwind(|| passed(&out)).is_err());
}

#[test]
fn a_child_that_ran_no_test_is_not_passed() {
    let out = alone(module_path!(), "no_test_has_this_name")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "libtest exits zero when it runs nothing"
    );
    assert!(std::panic::catch_unwind(|| passed(&out)).is_err());
}

/// Set only in the child of the test below, by that test through its
/// `OwnProcess`.
const SET_IN_THE_CHILD: &str = "HOMMA_FIXTURE_TEST_SET_IN_THE_CHILD";

/// The path of the test below, as the runner names its thread.
const SETS_IN_THE_CHILD: &str =
    "tests::a_variable_set_in_its_own_process_stays_out_of_the_test_process";

/// The file the child of the test below leaves for the process that started
/// it, named by that process's id.
fn left_for(parent: u32) -> std::path::PathBuf {
    std::env::temp_dir().join(format!("homma-fixture-left-by-a-child-of-{parent}"))
}

#[test]
fn a_variable_set_in_its_own_process_stays_out_of_the_test_process() {
    let Some(own) = own_process() else {
        assert!(
            std::env::var_os(SET_IN_THE_CHILD).is_none(),
            "the variable stays in the child"
        );
        // The body ran, and ran in a child of this process.
        let left = left_for(std::process::id());
        assert!(left.exists(), "the child never ran the body");
        std::fs::remove_file(left).unwrap();
        return;
    };
    // This is the child `own_process` starts for this test, and not the test
    // process: only that child is given the variable naming the test.
    assert_eq!(
        std::env::var(OWN_PROCESS).as_deref(),
        Ok(SETS_IN_THE_CHILD),
        "the body runs only in the child started for it"
    );
    // SAFETY: this test's own process, and the test has started no thread.
    unsafe { own.set_var(SET_IN_THE_CHILD, "1") };
    assert!(std::env::var_os(SET_IN_THE_CHILD).is_some());
    std::fs::write(left_for(std::os::unix::process::parent_id()), "").unwrap();
}

/// Set by the test below in its child, after its one witness is taken.
const SET_BY_THE_FIRST_WITNESS: &str = "HOMMA_FIXTURE_TEST_SET_BY_THE_FIRST_WITNESS";

#[test]
fn a_second_own_process_in_the_child_is_refused() {
    let Some(own) = own_process() else {
        return;
    };
    // On the test's own thread again.
    assert!(
        std::panic::catch_unwind(own_process).is_err(),
        "a second witness was given on the test's own thread"
    );
    // On a thread the test body names with the test's own path.
    let path = std::thread::current().name().unwrap().to_string();
    let asked = std::thread::Builder::new()
        .name(path)
        .spawn(|| own_process().is_some())
        .unwrap()
        .join();
    assert!(
        asked.is_err(),
        "a second witness was given on a thread named for the test"
    );
    // The refusals take nothing from the witness the test holds.
    // SAFETY: this test's own process, and the thread above has ended.
    unsafe { own.set_var(SET_BY_THE_FIRST_WITNESS, "1") };
    assert!(std::env::var_os(SET_BY_THE_FIRST_WITNESS).is_some());
}

#[test]
fn a_call_from_a_thread_named_for_another_test_fails() {
    // A test that never calls `own_process`, a name no test has, and no name.
    for other in [
        Some("tests::a_script_planted_to_stay_unrun_keeps_the_mode_it_was_given"),
        Some("tests::no_test_has_this_name"),
        None,
    ] {
        let mut thread = std::thread::Builder::new();
        if let Some(name) = other {
            thread = thread.name(name.to_string());
        }
        let asked = thread.spawn(|| own_process().is_none()).unwrap().join();
        assert!(asked.is_err(), "{other:?} was taken for this test");
    }
    // The control: on a thread named for a test that calls it, the call passes.
    let asked = std::thread::Builder::new()
        .name(NAMED.to_string())
        .spawn(|| own_process().is_none())
        .unwrap()
        .join();
    assert!(matches!(asked, Ok(true)), "{asked:?}");
}

/// The path of the test below, as the runner names its thread.
const NAMED: &str = "tests::the_child_is_given_the_path_of_its_one_test";

#[test]
fn the_child_is_given_the_path_of_its_one_test() {
    if own_process().is_some() {
        assert_eq!(std::env::var(OWN_PROCESS).as_deref(), Ok(NAMED));
    }
}

/// Set in the test process by the test below, before it starts its child.
const FAIL_IN_THE_CHILD: &str = "HOMMA_FIXTURE_TEST_FAIL_IN_THE_CHILD";

#[test]
fn a_test_failing_in_its_own_process_fails_where_it_was_started() {
    let name = "a_test_failing_in_its_own_process_fails_where_it_was_started";
    if std::env::var_os(FAIL_IN_THE_CHILD).is_some() {
        if own_process().is_some() {
            panic!("the child fails");
        }
        return;
    }
    // Failing control of the one above: started here with the variable given
    // to its command alone, the test asks for its own process, which fails,
    // and that failure fails the test that asked.
    let out = alone(module_path!(), name)
        .env(FAIL_IN_THE_CHILD, "1")
        .output()
        .unwrap();
    assert!(std::panic::catch_unwind(|| passed(&out)).is_err());
}

#[test]
fn a_child_that_ran_eleven_tests_is_not_one_that_ran_its_one() {
    // Failing control: a check for the substring "1 passed" takes this summary.
    use std::os::unix::process::ExitStatusExt;
    let out = Output {
        status: std::process::ExitStatus::from_raw(0),
        stdout: b"running 11 tests\n\ntest result: ok. 11 passed; 0 failed; 0 ignored\n".to_vec(),
        stderr: Vec::new(),
    };
    assert!(std::panic::catch_unwind(|| passed(&out)).is_err());
}
