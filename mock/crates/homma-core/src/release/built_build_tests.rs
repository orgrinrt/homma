//! The digest, the word the tag is looked for as, and the builder that takes
//! variables out of an environment.

use super::*;

#[test]
fn the_digest_is_the_published_sha256_of_the_bytes() {
    // fails where the digest is of another algorithm, of a prefix of the bytes, or not hex
    assert_eq!(
        sha256_hex(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert_eq!(
        sha256_hex(b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
}

#[test]
fn the_tag_is_held_only_as_a_word_of_its_own() {
    // fails where the tag is looked for as a substring, so `0.1.0` is found in `0.1.0-rc.1`
    assert!(holds_word("homma 0.1.0\n", "0.1.0"));
    assert!(holds_word("0.1.0", "0.1.0"));
    assert!(holds_word("homma (0.1.0)", "0.1.0"));
    assert!(holds_word("homma: v0.1.0, built", "v0.1.0"));
    assert!(!holds_word("homma 0.1.0-rc.1", "0.1.0"));
    assert!(!holds_word("homma 10.1.0", "0.1.0"));
    assert!(!holds_word("homma 0.1.01", "0.1.0"));
    assert!(!holds_word("", "0.1.0"));
}

#[test]
fn the_real_builder_takes_a_variable_out_of_the_environment_it_inherits() {
    // fails where the cleared variables are not removed: the child then prints the variable
    let key = "CARGO_MANIFEST_DIR";
    assert!(std::env::var_os(key).is_some(), "the test runs under cargo");
    let dir = std::env::temp_dir();
    let print = ["-c", "echo \"${CARGO_MANIFEST_DIR-unset}\""];
    let kept = RealBuild.run(&dir, "sh", &print, &[], &[]).unwrap();
    assert_ne!(kept.stdout.trim(), "unset");
    let cleared = RealBuild
        .run(&dir, "sh", &print, &[key.to_string()], &[])
        .unwrap();
    assert_eq!(cleared.stdout.trim(), "unset");
    let set = RealBuild
        .run(&dir, "sh", &print, &[key.to_string()], &[(key, "given")])
        .unwrap();
    assert_eq!(set.stdout.trim(), "given");
}

#[test]
fn the_cleared_list_names_what_the_design_removes() {
    // fails where a variable the design lists is dropped from the list
    for k in [
        "RUSTFLAGS",
        "CARGO_ENCODED_RUSTFLAGS",
        "CARGO_BUILD_RUSTFLAGS",
        "CARGO_BUILD_TARGET",
        "CARGO_TARGET_DIR",
        "CARGO_BUILD_TARGET_DIR",
        "RUSTUP_TOOLCHAIN",
    ] {
        assert!(CLEARED.contains(&k), "{k}");
    }
}
