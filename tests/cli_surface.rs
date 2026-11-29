//! The command surface, offline: help, exit codes, `info`, `config`.

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use assert_cmd::Command;
use predicates::prelude::*;
use predicates::str::contains;

static N: AtomicUsize = AtomicUsize::new(0);

/// A config directory of its own for each test.
fn config_dir() -> PathBuf {
    let n = N.fetch_add(1, Ordering::SeqCst);
    let d = std::env::temp_dir().join(format!("kampay-test-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn kampay(dir: &PathBuf) -> Command {
    let mut c = Command::cargo_bin("kampay").unwrap();
    c.env("XDG_CONFIG_HOME", dir).env_remove("NO_COLOR");
    c
}

#[test]
fn every_help_renders() {
    let d = config_dir();
    for args in [
        vec!["--help"],
        vec!["config", "--help"],
        vec!["config", "path", "--help"],
        vec!["config", "show", "--help"],
        vec!["config", "set", "--help"],
        vec!["config", "unset", "--help"],
        vec!["self-update", "--help"],
        vec!["completions", "--help"],
        vec!["info", "--help"],
    ] {
        kampay(&d).args(&args).assert().success();
    }
}

#[test]
fn info_lists_no_reader_and_no_sign_in() {
    let d = config_dir();
    let out = kampay(&d).arg("info").assert().success().get_output().stdout.clone();
    let v: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(v["schema"], "cli-info/v1");
    assert_eq!(v["name"], "kampay");
    assert_eq!(v["auth"]["required"], false);
}

#[test]
fn the_biller_is_kept_in_local_config() {
    let d = config_dir();
    kampay(&d)
        .args(["config", "set", "biller", "Example Billing"])
        .assert()
        .success();
    kampay(&d)
        .args(["config", "show", "--json"])
        .assert()
        .success()
        .stdout(contains("Example Billing"));
    kampay(&d).args(["config", "unset", "biller"]).assert().success();
    kampay(&d)
        .args(["config", "show", "--json"])
        .assert()
        .success()
        .stdout(contains("biller").not());
}

#[test]
fn bad_input_is_exit_2() {
    let d = config_dir();
    kampay(&d).args(["config", "set", "nope", "x"]).assert().code(2);
    kampay(&d).args(["config", "set", "biller", "  "]).assert().code(2);
    kampay(&d)
        .args(["config", "set", "nope", "x", "--json"])
        .assert()
        .code(2)
        .stdout(contains("\"code\": \"usage\""));
    kampay(&d).arg("bills").assert().code(2);
}

#[test]
fn no_color_is_accepted() {
    let d = config_dir();
    kampay(&d).env("NO_COLOR", "1").arg("info").assert().success();
}
