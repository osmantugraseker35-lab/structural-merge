mod git;
mod setup;

use std::path::Path;
use std::process::ExitCode;

use kaynak_cekirdek::lang::{LANGS, Lang};
use kaynak_cekirdek::parse::parse;
use kaynak_cekirdek::render::{Markers, Side, choose, read_markers, render};
use kaynak_cekirdek::{How, Merged, Reason, improve};

const HELP: &str = "\
Git çakışmalarını kodun yapısına bakarak çözer.

  kaynak kur [--genel]       bu depoda (ya da bütün depolarda) birleştirmeleri üstlenir
  kaynak kaldir [--genel]    git'i eski hâline döndürür
  kaynak coz [dosya...]      süren birleştirmede kalmış çakışmaları çözer
      --ekle                 çakışması kalmayanları `git add` ile işaretler
      --zorla                elle değiştirilmiş dosyayı da baştan yazar
  kaynak birlestir <ortak ata> <bizim> <onların>
                             sonucu ekrana yazar
  kaynak diller              tanınan uzantılar

Çıkış kodu: 0 çakışma yok, 1 çakışma kaldı, 2 hata.";

/// Bundan büyük dosyada git'in sonucu kalır.
const LARGEST: usize = 4 << 20;

pub type Failure = String;

fn main() -> ExitCode {
    // Derin iç içe kodda ağaç gezmek ana iş parçacığının yığınına sığmayabilir.
    let work = std::thread::Builder::new().stack_size(512 << 20).spawn(|| run(&std::env::args().skip(1).collect::<Vec<_>>()));
    match work.map(|thread| thread.join()) {
        Ok(Ok(Ok(clean))) => ExitCode::from(u8::from(!clean)),
        Ok(Ok(Err(message))) => {
            eprintln!("kaynak: {message}");
            ExitCode::from(2)
        }
        _ => ExitCode::from(2),
    }
}

/// Çakışma kalmadıysa `true`.
fn run(args: &[String]) -> Result<bool, Failure> {
    let (flags, rest): (Vec<&str>, Vec<&str>) = args.iter().map(String::as_str).partition(|arg| arg.starts_with("--"));
    let known: &[&str] = match rest.first() {
        Some(&"kur" | &"kaldir") => &["--genel"],
        Some(&"coz") => &["--ekle", "--zorla"],
        Some(&"surucu") => return driver(&args[1..]),
        _ => &["--yardim", "--help"],
    };
    if let Some(flag) = flags.iter().find(|flag| !known.contains(flag)) {
        return Err(format!("tanınmayan seçenek: {flag}"));
    }
    let has = |name| flags.contains(&name);
    match rest[..] {
        ["kur"] => setup::install(has("--genel")).map(|()| true),
        ["kaldir"] => setup::remove(has("--genel")).map(|()| true),
        ["coz", ref files @ ..] => resolve(files, has("--ekle"), has("--zorla")),
        ["birlestir", base, left, right] => {
            let [first, ours, theirs] = [base, left, right].map(|path| read(Path::new(path)));
            let (text, merged) = combine(left, [&first?, &ours?, &theirs?], [base, left, right], 7)?;
            print!("{text}");
            Ok(merged.is_clean())
        }
        ["diller"] => {
            LANGS.iter().for_each(|lang| println!("{:<12} {}", lang.name, lang.extensions.join(" ")));
            Ok(true)
        }
        [] => {
            println!("{HELP}");
            Ok(true)
        }
        _ => Err("komut anlaşılmadı, `kaynak --yardim` yazın".into()),
    }
}

/// Git'in çağırdığı biçim. Sonuç bizim sürümün dosyasına yazılır.
fn driver(args: &[String]) -> Result<bool, Failure> {
    let [base, left, right, size, path, labels @ ..] = args else {
        return Err("sürücü git tarafından çağrılır, kurmak için `kaynak kur` yazın".into());
    };
    let texts = [base, left, right].map(|file| read(Path::new(file)));
    let [base, ours, theirs] = texts;
    // Eski git sürümleri etiketleri vermez, yer tutucu olduğu gibi gelir.
    let label = |at: usize, other: &'static str| labels.get(at).map(String::as_str).filter(|text| !text.starts_with('%')).unwrap_or(other);
    let labels = [label(0, "ortak ata"), label(1, "bizim"), label(2, "onların")];
    let merged = combine(path, [&base?, &ours?, &theirs?], labels, size.parse().unwrap_or(7))?;
    write(Path::new(left), &merged.0)?;
    report(path, &merged.1);
    Ok(merged.1.is_clean())
}

/// Birleştirme sırasında git'in bıraktığı çakışmalı dosyalar.
fn resolve(files: &[&str], add: bool, force: bool) -> Result<bool, Failure> {
    let root = git::root()?;
    let found = git::conflicted(files)?;
    if found.is_empty() {
        println!("Çakışan dosya yok.");
        return Ok(true);
    }
    let mut left_over = false;
    for name in &found {
        let path = root.join(name);
        let Some(sources) = git::stages(name) else {
            println!("{name}: bir taraf silmiş, eklemiş ya da metin değil, dokunulmadı");
            left_over = true;
            continue;
        };
        let sources = sources.each_ref().map(String::as_str);
        let now = read(&path)?;
        if !force && edited(&now, sources)? {
            println!("{name}: elle değiştirilmiş, dokunulmadı (baştan yazmak için --zorla)");
            left_over = true;
            continue;
        }
        let (mut text, merged) = combine(name, sources, ["ortak ata", "bizim", "onların"], 7)?;
        // Dizinde satır sonları çevrilmiş durur.
        if now.contains("\r\n") && !text.contains("\r\n") {
            text = text.replace('\n', "\r\n");
        }
        write(&path, &text)?;
        report(name, &merged);
        left_over |= !merged.is_clean();
        if add && merged.is_clean() {
            git::run(&["add", "--", &path.to_string_lossy()])?;
        }
    }
    Ok(!left_over)
}

/// Dosya git'in bıraktığı gibi değilse içinde emek vardır.
fn edited(now: &str, sources: [&str; 3]) -> Result<bool, Failure> {
    let unix = |text: String| text.replace("\r\n", "\n");
    let (now, then) = (read_markers(now, 7), git::merge_file(sources)?);
    Ok([Side::Left, Side::Right].iter().any(|&side| unix(choose(&now, side)) != unix(choose(&then, side))))
}

fn report(path: &str, merged: &Merged) {
    let left = merged.conflicts().count();
    let note = match (merged.how, merged.reason) {
        (How::Tree, _) if left == 0 => "çözüldü".to_owned(),
        (_, Some(Reason::Clean)) => return,
        (How::Tree, _) => format!("{left} çakışma kaldı"),
        (_, Some(Reason::Syntax)) => format!("{left} çakışma kaldı, sürümlerden birinin sözdizimi bozuk"),
        _ => format!("{left} çakışma kaldı, git'in sonucu bırakıldı"),
    };
    eprintln!("kaynak: {path}: {note}");
}

fn write(path: &Path, text: &str) -> Result<(), Failure> {
    std::fs::write(path, text).map_err(|error| format!("{}: {error}", path.display()))
}

fn read(path: &Path) -> Result<String, Failure> {
    let bytes = std::fs::read(path).map_err(|error| format!("{}: {error}", path.display()))?;
    String::from_utf8(bytes).map_err(|_| format!("{}: UTF-8 değil", path.display()))
}

/// Git'in sonucundan başlar, çakışma varsa ağaca bakar. Dil tanınmıyorsa git'in sonucu kalır.
fn combine(path: &str, sources: [&str; 3], labels: [&str; 3], size: usize) -> Result<(String, Merged), Failure> {
    let plain = git::merge_file(sources)?;
    let markers = Markers { size, left: labels[1].into(), right: labels[2].into(), base: git::shows_base().then(|| labels[0].to_owned()) };
    let small = sources.iter().all(|text| text.len() < LARGEST);
    let Some(lang) = Lang::for_path(path).filter(|_| small) else {
        let merged = Merged { pieces: plain, how: How::Lines, reason: None };
        return Ok((render(&merged.pieces, &markers), merged));
    };
    let attempt = std::panic::catch_unwind(|| improve(lang, &|text| parse(lang, text), sources, plain.clone(), false));
    let merged = attempt.unwrap_or(Merged { pieces: plain, how: How::Lines, reason: None });
    Ok((render(&merged.pieces, &markers), merged))
}
