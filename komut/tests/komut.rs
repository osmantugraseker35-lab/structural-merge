//! Git çalıştırmayan komutlar.

use std::process::{Command, Output};

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_kaynak")).args(args).output().unwrap()
}

#[test]
fn short_help_flag_works() {
    let out = run(&["-h"]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(out.stdout.starts_with(b"Resolves git conflicts"));
}

#[test]
fn turkish_error_suggests_turkish_help() {
    let out = run(&["bozuk", "--lang", "tr"]);
    assert!(String::from_utf8_lossy(&out.stderr).contains("`kaynak --yardim --lang tr`"), "{out:?}");
}

/// `cargo install --git` depoda bu adla ilk bulduğunu kurar, masaüstü paketi sayfa derlenmeden kurulamaz.
#[test]
fn package_name_differs_from_the_desktop_one() {
    let desktop = include_str!("../../masaustu/Cargo.toml");
    let name = desktop.lines().find(|line| line.starts_with("name =")).unwrap();
    assert_ne!(name, format!("name = \"{}\"", env!("CARGO_PKG_NAME")));
}
