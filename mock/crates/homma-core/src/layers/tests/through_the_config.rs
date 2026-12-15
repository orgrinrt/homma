//! The layers read through a loaded config.

use super::*;
use crate::Config;

const MANIFEST: &str = "[workspace]\nname = \"w\"\n";

fn load(dir: &Path) -> Config {
    Config::from_path(&dir.join("homma.toml")).unwrap()
}

#[test]
fn a_loaded_config_carries_the_merged_tables() {
    let d = tempfile::tempdir().unwrap();
    write(
        d.path(),
        "homma.toml",
        &format!(
            "{MANIFEST}[[hooks.pre-commit]]\nrun = \"base\"\n[[agent.hooks.Stop]]\nrun = \"scripts/base-stop\"\n"
        ),
    );
    write(
        d.path(),
        "homma.local.toml",
        "[instance]\nwork = \"x\"\n[[hooks.pre-commit]]\nrun = \"local\"\n[[agent.hooks.Stop]]\nrun = \"scripts/local-stop\"\n",
    );
    let cfg = load(d.path());
    assert_eq!(runs(&cfg.hooks, "pre-commit"), vec!["base", "local"]);
    let stops: Vec<&str> = cfg.agent.hooks.iter().map(|(_, r)| r.run()).collect();
    assert_eq!(stops, vec!["scripts/base-stop", "scripts/local-stop"]);
}

#[test]
fn the_default_list_is_the_clones_own_file_alone() {
    let d = tempfile::tempdir().unwrap();
    write(d.path(), "homma.toml", MANIFEST);
    write(
        d.path(),
        "homma.team.toml",
        "[[hooks.pre-commit]]\nrun = \"team\"\n",
    );
    let cfg = load(d.path());
    assert!(
        cfg.hooks.entries("pre-commit").is_empty(),
        "a file nobody named is not read, however it is spelled"
    );
    write(
        d.path(),
        "homma.toml",
        &format!("layers = [\"homma.team.toml\"]\n{MANIFEST}"),
    );
    let cfg = load(d.path());
    assert_eq!(runs(&cfg.hooks, "pre-commit"), vec!["team"]);
}

#[test]
fn a_broken_overlay_is_carried_on_the_config_naming_the_file_and_the_others_still_apply() {
    let d = tempfile::tempdir().unwrap();
    write(
        d.path(),
        "homma.toml",
        &format!("layers = [\"homma.a.toml\", \"homma.b.toml\"]\n{MANIFEST}"),
    );
    write(d.path(), "homma.a.toml", "[[hooks.pre-commit]]\nrun = \n");
    write(
        d.path(),
        "homma.b.toml",
        "[[hooks.pre-commit]]\nrun = \"b\"\n",
    );
    let cfg = load(d.path());
    assert_eq!(cfg.layer_errors.len(), 1, "{:?}", cfg.layer_errors);
    assert!(
        cfg.layer_errors[0].contains("homma.a.toml"),
        "{:?}",
        cfg.layer_errors
    );
    assert!(
        cfg.layer_errors[0].contains("line 2"),
        "the cause reaches the config: {:?}",
        cfg.layer_errors
    );
    assert_eq!(runs(&cfg.hooks, "pre-commit"), vec!["b"]);
    // and a clean load carries none, which is the control
    write(
        d.path(),
        "homma.a.toml",
        "[[hooks.pre-commit]]\nrun = \"a\"\n",
    );
    assert!(load(d.path()).layer_errors.is_empty());
}

#[test]
fn a_clones_own_session_role_is_read_through_the_layers_over_the_manifests() {
    let d = tempfile::tempdir().unwrap();
    write(
        d.path(),
        "homma.toml",
        &format!("{MANIFEST}[session]\nrole = \"helper\"\nrole_var = \"V\"\n"),
    );
    let cfg = load(d.path());
    assert_eq!(
        cfg.session.role.as_ref().map(|r| r.as_str()),
        Some("helper")
    );
    write(
        d.path(),
        "homma.local.toml",
        "[instance]\nwork = \"x\"\n[session]\nrole = \"coordinator\"\n",
    );
    let cfg = load(d.path());
    assert_eq!(cfg.layer_errors, Vec::<String>::new());
    assert_eq!(
        cfg.session.role.as_ref().map(|r| r.as_str()),
        Some("coordinator")
    );
    assert_eq!(cfg.session.role_var.as_deref(), Some("V"));
    assert!(
        crate::local::Local::parse("[instance]\nwork = \"x\"\n[session]\nrole = \"coordinator\"\n")
            .is_ok()
    );
}

#[test]
fn a_later_overlay_s_session_role_is_taken_over_an_earlier_one_s() {
    let d = tempfile::tempdir().unwrap();
    write(
        d.path(),
        "homma.toml",
        &format!("layers = [\"homma.team.toml\", \"homma.local.toml\"]\n{MANIFEST}"),
    );
    write(d.path(), "homma.team.toml", "[session]\nrole = \"team\"\n");
    let cfg = load(d.path());
    assert_eq!(cfg.session.role.as_ref().map(|r| r.as_str()), Some("team"));
    write(
        d.path(),
        "homma.local.toml",
        "[instance]\nwork = \"x\"\n[session]\nrole = \"mine\"\n",
    );
    let cfg = load(d.path());
    assert_eq!(cfg.session.role.as_ref().map(|r| r.as_str()), Some("mine"));
}

#[test]
fn a_session_key_other_than_role_in_an_overlay_is_refused_naming_the_file() {
    let d = tempfile::tempdir().unwrap();
    write(
        d.path(),
        "homma.toml",
        &format!("layers = [\"homma.team.toml\"]\n{MANIFEST}"),
    );
    write(d.path(), "homma.team.toml", "[session]\nrole_var = \"V\"\n");
    let cfg = load(d.path());
    assert_eq!(cfg.layer_errors.len(), 1, "{:?}", cfg.layer_errors);
    assert!(
        cfg.layer_errors[0].contains("homma.team.toml"),
        "{:?}",
        cfg.layer_errors
    );
    assert_eq!(cfg.session.role_var, None);
}

#[test]
fn a_layer_name_that_is_a_path_is_refused_when_the_manifest_loads() {
    let err = Config::parse(&format!("layers = [\"../homma.x.toml\"]\n{MANIFEST}")).unwrap_err();
    assert!(err.to_string().contains("does not parse"), "{err}");
}
