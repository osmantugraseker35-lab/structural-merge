use std::path::{Path, PathBuf};

use kaynak_cekirdek::lang::LANGS;

use crate::{Failure, git, say};

const BEGIN: &str = "# kaynak: başı";
const END: &str = "# kaynak: sonu";

fn attributes(global: bool) -> Result<PathBuf, Failure> {
    if !global {
        return git::run(&["rev-parse", "--path-format=absolute", "--git-path", "info/attributes"]).map(PathBuf::from);
    }
    if let Some(path) =
        git::run(&["config", "--global", "--type=path", "--get", "core.attributesFile"]).ok().filter(|path| !path.is_empty())
    {
        return Ok(path.into());
    }
    let home = || std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")).map(|home| Path::new(&home).join(".config"));
    let config = std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).or_else(home);
    config.map(|folder| folder.join("git/attributes")).ok_or_else(|| say!("home folder not found", "ev klasörü bulunamadı"))
}

/// Dosyadaki bize ait bölümü çıkarır.
fn without(text: &str) -> String {
    match (text.find(BEGIN), text.find(END)) {
        (Some(from), Some(to)) if from < to => {
            let to = text[to..].find('\n').map_or(text.len(), |at| to + at + 1);
            format!("{}{}", &text[..from], &text[to..])
        }
        _ => text.to_owned(),
    }
}

fn current(path: &Path) -> Result<String, Failure> {
    match std::fs::read_to_string(path) {
        Ok(text) => Ok(text),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
        Err(error) => Err(format!("{}: {error}", path.display())),
    }
}

fn save(path: &Path, text: &str) -> Result<(), Failure> {
    let folder = path.parent().map_or(Ok(()), std::fs::create_dir_all);
    folder.and_then(|()| std::fs::write(path, text)).map_err(|error| format!("{}: {error}", path.display()))
}

pub fn install(global: bool) -> Result<(), Failure> {
    let scope = if global { "--global" } else { "--local" };
    let path = attributes(global)?;
    let mut text = without(&current(&path)?);
    if !text.is_empty() && !text.ends_with('\n') {
        text.push('\n');
    }
    text.push_str(&format!("{BEGIN}\n"));
    LANGS.iter().flat_map(|lang| lang.extensions).for_each(|extension| text.push_str(&format!("*.{extension} merge=kaynak\n")));
    // Kilit dosyası birleştirilmez, yeniden üretilir.
    text.push_str(&format!("package-lock.json !merge\n{END}\n"));

    let program = std::env::current_exe().map_err(|error| error.to_string())?;
    let program = program.to_string_lossy().replace('\\', "/").replace('\'', r"'\''");
    let name = say!("merge that looks at the structure of the code", "kodun yapısına bakan birleştirme");
    git::run(&["config", scope, "merge.kaynak.name", &name])?;
    // Program silinmişse ya da dosyayı okuyamadıysa git dosyayı işaretsiz, yalnızca bizim hâliyle bırakırdı.
    // Git sürücüyü sonradan çağırır, Türkçe isteniyorsa komuta yazılır.
    let lang = if say::turkish() { " --lang tr" } else { "" };
    let driver = format!(
        "'{program}'{lang} surucu %O %A %B %L %P %S %X %Y; s=$?; test $s -lt 2 && exit $s; \
         git merge-file --marker-size=%L -L %X -L %S -L %Y %A %O %B"
    );
    git::run(&["config", scope, "merge.kaynak.driver", &driver])?;
    save(&path, &text)?;
    println!("{}", say!("Installed: {}", "Kuruldu: {}", path.display()));
    Ok(())
}

pub fn remove(global: bool) -> Result<(), Failure> {
    let scope = if global { "--global" } else { "--local" };
    let path = attributes(global)?;
    let text = current(&path)?;
    if text.contains(BEGIN) {
        save(&path, &without(&text))?;
    }
    if git::config("merge.kaynak.driver", &[scope]).is_some() {
        git::run(&["config", scope, "--remove-section", "merge.kaynak"])?;
    }
    println!("{}", say!("Removed.", "Kaldırıldı."));
    Ok(())
}
