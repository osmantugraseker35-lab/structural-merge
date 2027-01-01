//! Yazıların dili. İngilizcedir, `--lang tr` ile Türkçe olur. Dosyaya yazılan etiketler dile bağlı değildir.

use std::sync::atomic::{AtomicBool, Ordering};

use crate::Failure;

static TURKISH: AtomicBool = AtomicBool::new(false);

pub fn turkish() -> bool {
    TURKISH.load(Ordering::Relaxed)
}

macro_rules! say {
    ($english:literal, $turkish:literal $(, $arg:expr)*) => {
        if $crate::say::turkish() { format!($turkish $(, $arg)*) } else { format!($english $(, $arg)*) }
    };
}

/// `--lang` seçeneğini ayırır. Sürücüde `surucu`dan sonrası git'in verdiğidir, dokunulmaz.
pub fn take_language(args: &[String]) -> Result<Vec<&str>, Failure> {
    let mut args = args.iter().map(String::as_str);
    let mut rest = Vec::new();
    while let Some(arg) = args.next() {
        let value = match arg {
            "--lang" => args.next().unwrap_or_default(),
            _ => match arg.strip_prefix("--lang=") {
                Some(value) => value,
                None => {
                    rest.push(arg);
                    if rest == ["surucu"] {
                        rest.extend(args.by_ref());
                    }
                    continue;
                }
            },
        };
        match value {
            "tr" => TURKISH.store(true, Ordering::Relaxed),
            "en" => TURKISH.store(false, Ordering::Relaxed),
            other => return Err(format!("--lang {other}: tr, en")),
        }
    }
    Ok(rest)
}
