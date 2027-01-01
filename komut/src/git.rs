use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use kaynak_cekirdek::render::{Piece, read_markers};

use crate::Failure;

fn output(args: &[&str]) -> Result<Output, Failure> {
    Command::new("git")
        .args(args)
        .stdin(Stdio::null())
        .output()
        .map_err(|error| say!("could not run git: {error}", "git çalıştırılamadı: {error}"))
}

pub fn run(args: &[&str]) -> Result<String, Failure> {
    let out = output(args)?;
    if out.status.success() {
        return Ok(String::from_utf8_lossy(&out.stdout).trim_end_matches('\n').to_owned());
    }
    Err(String::from_utf8_lossy(&out.stderr).trim().to_owned())
}

/// Ayar yoksa boş.
pub fn config(name: &str, scope: &[&str]) -> Option<String> {
    run(&[&["config"], scope, &["--get", name]].concat()).ok().filter(|value| !value.is_empty())
}

pub fn shows_base() -> bool {
    config("merge.conflictStyle", &[]).is_some_and(|style| style.ends_with("diff3"))
}

/// Dosyada `<<<<<<<` satırı geçse de karışmayacak kadar uzun.
const SIZE: usize = 60;

pub fn merge_file(sources: [&str; 3]) -> Result<Vec<Piece>, Failure> {
    let folder = Folder::new()?;
    let files = ["ata", "bizim", "onlarin"].map(|name| folder.0.join(name));
    for (file, text) in files.iter().zip(sources) {
        std::fs::write(file, text).map_err(|error| format!("{}: {error}", file.display()))?;
    }
    let [base, left, right] = files.each_ref().map(|file| file.to_string_lossy());
    let size = format!("--marker-size={SIZE}");
    let out = output(&["merge-file", "-p", "--diff3", "--diff-algorithm=histogram", &size, &left, &base, &right])?;
    // Çıkış kodu çakışma sayısıdır, 128 ve üstü hatadır.
    if out.status.code().is_none_or(|code| code >= 128) {
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_owned());
    }
    Ok(read_markers(&String::from_utf8_lossy(&out.stdout), SIZE))
}

struct Folder(PathBuf);

impl Folder {
    fn new() -> Result<Self, Failure> {
        let base = std::env::temp_dir();
        for at in 0..1000 {
            let path = base.join(format!("kaynak-{}-{at}", std::process::id()));
            match std::fs::create_dir(&path) {
                Ok(()) => return Ok(Folder(path)),
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
                Err(error) => return Err(format!("{}: {error}", path.display())),
            }
        }
        Err(say!("could not create a temporary folder", "geçici klasör açılamadı"))
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Çakışan dosyalar, depo köküne göre.
pub fn conflicted(files: &[&str]) -> Result<Vec<String>, Failure> {
    let args = [&["diff", "--name-only", "--diff-filter=U", "-z", "--no-relative", "--"], files].concat();
    Ok(run(&args)?.split('\0').filter(|name| !name.is_empty()).map(str::to_owned).collect())
}

/// Dizindeki üç sürüm. Bir taraf silmişse ya da ikisi de yeni eklemişse eksiktir.
pub fn stages(path: &str) -> Option<[String; 3]> {
    let stage = |n: u8| {
        let out = output(&["show", &format!(":{n}:{path}")]).ok()?;
        String::from_utf8(out.stdout).ok().filter(|_| out.status.success())
    };
    Some([stage(1)?, stage(2)?, stage(3)?])
}

pub fn root() -> Result<PathBuf, Failure> {
    run(&["rev-parse", "--show-toplevel"]).map(|path| Path::new(&path).to_owned())
}
