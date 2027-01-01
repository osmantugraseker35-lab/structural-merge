//! Geçici bir depoda gerçek `git merge` ile.

use std::path::PathBuf;
use std::process::{Command, Output};

const PROGRAM: &str = env!("CARGO_BIN_EXE_kaynak");

struct Repo(PathBuf);

impl Repo {
    /// `sol` ve `sag` dallarında aynı satırı başka başka değiştirir.
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("kaynak deneme-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).unwrap();
        let repo = Repo(path);
        repo.git(&["init", "-q", "-b", "ana"]);
        repo.commit("import { a } from 'x';\n\nf(1, 2);\n", "ilk");
        repo.git(&["checkout", "-q", "-b", "sag"]);
        repo.commit("import { a, c } from 'x';\n\nf(1, 3);\n", "sağ");
        repo.git(&["checkout", "-q", "ana"]);
        repo.commit("import { a, b } from 'x';\n\nf(0, 2);\n", "sol");
        repo
    }

    fn run(&self, program: &str, args: &[&str]) -> Output {
        let home = self.0.join(".git");
        let mut command = Command::new(program);
        command
            .args(args)
            .current_dir(&self.0)
            .env("HOME", &home)
            .env("XDG_CONFIG_HOME", home.join("ayar"))
            .env("GIT_CONFIG_GLOBAL", home.join("genel"))
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .envs([("GIT_AUTHOR_NAME", "a"), ("GIT_AUTHOR_EMAIL", "a@a"), ("GIT_COMMITTER_NAME", "a"), ("GIT_COMMITTER_EMAIL", "a@a")]);
        loop {
            match command.output() {
                // Kopyalanan programın yazma ucu, o sırada süreç açan başka bir testte bir an açık kalabilir.
                Err(error) if error.kind() == std::io::ErrorKind::ExecutableFileBusy => {
                    std::thread::sleep(std::time::Duration::from_millis(20));
                }
                out => return out.unwrap(),
            }
        }
    }

    #[track_caller]
    fn git(&self, args: &[&str]) -> String {
        let out = self.run("git", args);
        assert!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
        String::from_utf8_lossy(&out.stdout).into_owned()
    }

    fn commit(&self, text: &str, message: &str) {
        std::fs::write(self.file(), text).unwrap();
        self.git(&["add", "a.js"]);
        self.git(&["commit", "-q", "-m", message]);
    }

    fn file(&self) -> PathBuf {
        self.0.join("a.js")
    }

    fn text(&self) -> String {
        std::fs::read_to_string(self.file()).unwrap()
    }
}

impl Drop for Repo {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

const MERGED: &str = "import { a, b, c } from 'x';\n\nf(0, 3);\n";

#[test]
fn git_calls_the_driver() {
    for scope in [&["kur"][..], &["kur", "--genel"]] {
        let repo = Repo::new(&format!("surucu{}", scope.len()));
        assert_eq!(repo.run(PROGRAM, scope).status.code(), Some(0));
        repo.git(&["merge", "-q", "sag", "-m", "birleşti"]);
        assert_eq!(repo.text(), MERGED);

        let remove = [&["kaldir"], &scope[1..]].concat();
        assert_eq!(repo.run(PROGRAM, &remove).status.code(), Some(0));
        repo.git(&["reset", "-q", "--hard", "HEAD~1"]);
        assert_eq!(repo.run("git", &["merge", "sag"]).status.code(), Some(1));
    }
}

#[test]
fn deleted_program_leaves_markers() {
    let repo = Repo::new("silinen");
    let copy = repo.0.join(".git/kaynak'ın kopyası.exe");
    std::fs::copy(PROGRAM, &copy).unwrap();
    assert!(repo.run(copy.to_str().unwrap(), &["kur"]).status.success());
    let away = copy.with_extension("yok");
    std::fs::rename(&copy, &away).unwrap();
    assert_eq!(repo.run("git", &["merge", "sag"]).status.code(), Some(1));
    assert!(repo.text().contains("<<<<<<< HEAD\n") && repo.text().contains(">>>>>>> sag\n"), "{}", repo.text());

    std::fs::rename(&away, &copy).unwrap();
    repo.git(&["merge", "--abort"]);
    repo.git(&["merge", "-q", "sag", "-m", "birleşti"]);
    assert_eq!(repo.text(), MERGED);
}

#[test]
fn text_in_another_encoding_is_left_to_git() {
    let repo = Repo::new("kodlama");
    let commit = |text: &[u8]| {
        std::fs::write(repo.file(), text).unwrap();
        repo.git(&["commit", "-qam", "latin1"]);
    };
    commit(b"// \xfe\nf(1);\n");
    repo.git(&["checkout", "-q", "-b", "diger"]);
    commit(b"// \xfe\nf(2);\n");
    repo.git(&["checkout", "-q", "ana"]);
    commit(b"// \xfe\nf(3);\n");
    repo.run(PROGRAM, &["kur"]);
    assert_eq!(repo.run("git", &["merge", "diger"]).status.code(), Some(1));
    assert_eq!(std::fs::read(repo.file()).unwrap(), b"// \xfe\n<<<<<<< HEAD\nf(3);\n=======\nf(2);\n>>>>>>> diger\n");
}

#[test]
fn conflicts_left_by_git_are_resolved() {
    let repo = Repo::new("coz");
    repo.run("git", &["merge", "sag"]);
    assert!(repo.text().contains("<<<<<<< HEAD"));
    assert_eq!(repo.run(PROGRAM, &["coz", "--ekle"]).status.code(), Some(0));
    assert_eq!(repo.text(), MERGED);
    assert_eq!(repo.git(&["diff", "--name-only", "--diff-filter=U"]), "");
}

#[test]
fn work_in_progress_is_not_overwritten() {
    let repo = Repo::new("emek");
    repo.run("git", &["merge", "sag"]);
    let half = repo.text().replace("f(0, 2);", "f(0, 2); // bakılacak");
    std::fs::write(repo.file(), &half).unwrap();
    assert_eq!(repo.run(PROGRAM, &["coz"]).status.code(), Some(1));
    assert_eq!(repo.text(), half);
    assert_eq!(repo.run(PROGRAM, &["coz", "--zorla"]).status.code(), Some(0));
    assert_eq!(repo.text(), MERGED);
}

#[test]
fn real_conflict_keeps_labels_and_fails() {
    let repo = Repo::new("kalan");
    repo.commit("import { a, b } from 'x';\n\nf(0, 9);\n", "sol 2");
    repo.run(PROGRAM, &["kur"]);
    assert_eq!(repo.run("git", &["merge", "sag"]).status.code(), Some(1));
    assert_eq!(repo.text(), "import { a, b, c } from 'x';\n\n<<<<<<< HEAD\nf(0, 9);\n=======\nf(0, 3);\n>>>>>>> sag\n");
}

#[test]
fn unknown_files_get_the_result_of_git() {
    let repo = Repo::new("dil");
    let write = |name: &str, text: &str| std::fs::write(repo.0.join(name), text).unwrap();
    write("ata.txt", "bir\niki\nüç\n");
    write("sol.txt", "BİR\niki\nüç\n");
    write("sag.txt", "bir\niki\nÜÇ\n");
    let out = repo.run(PROGRAM, &["birlestir", "ata.txt", "sol.txt", "sag.txt"]);
    assert_eq!((out.status.code(), String::from_utf8(out.stdout).unwrap().as_str()), (Some(0), "BİR\niki\nÜÇ\n"));
    assert_eq!(repo.run(PROGRAM, &["birlestir", "yok", "sol.txt", "sag.txt"]).status.code(), Some(2));
}

#[test]
fn output_is_english_unless_turkish_is_asked() {
    let mut files = Vec::new();
    let runs: [(&[&str], &str, &str, &str); 2] = [
        (&["install"], "Installed: ", "kaynak: a.js: 1 conflict left", "kaynak install [--global]"),
        (&["kur", "--lang", "tr"], "Kuruldu: ", "kaynak: a.js: 1 çakışma kaldı", "kaynak kur [--genel]"),
    ];
    for (install, installed, left, usage) in runs {
        let lang = &install[1..];
        let repo = Repo::new(&format!("yazi{}", lang.len()));
        repo.commit("import { a, b } from 'x';\n\nf(0, 9);\n", "sol 2");
        let out = repo.run(PROGRAM, install);
        assert!(String::from_utf8_lossy(&out.stdout).starts_with(installed), "{out:?}");
        let out = repo.run("git", &["merge", "sag"]);
        assert!(String::from_utf8_lossy(&out.stderr).contains(left), "{out:?}");
        files.push(repo.text());
        let help = repo.run(PROGRAM, &[&["--help"][..], lang].concat());
        assert!(String::from_utf8_lossy(&help.stdout).contains(usage), "{help:?}");
    }
    assert_eq!(files[0], files[1]);
}
