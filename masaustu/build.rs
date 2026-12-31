//! app.txt: 1. satır pencere başlığı, 2. satır derlenmiş sayfanın klasörü,
//! varsa 3. satır "yol-öneki adres": o yol önce internetten istenir.
use std::{env, fs, path::Path};

fn main() {
    println!("cargo:rerun-if-changed=app.txt");
    println!("cargo:rerun-if-changed=icon.ico");
    let config = fs::read_to_string("app.txt").expect("app.txt yok");
    let mut lines = config.lines().map(str::trim).filter(|line| !line.is_empty());
    let title = lines.next().expect("app.txt: başlık yok");
    let site = Path::new(lines.next().expect("app.txt: klasör yok"));
    let site = fs::canonicalize(site).expect("sayfa derlenmemiş");
    let (prefix, url) = lines.next().and_then(|line| line.split_once(' ')).unwrap_or_default();
    println!("cargo:rustc-env=APP_TITLE={title}");
    println!("cargo:rustc-env=APP_REMOTE_PREFIX={prefix}");
    println!("cargo:rustc-env=APP_REMOTE_URL={url}");

    let mut table = String::from("static FILES: &[(&str, &[u8])] = &[\n");
    walk(&site, &site, &mut table);
    table.push_str("];\n");
    assert!(table.contains("(\"index.html\""), "sayfa klasöründe index.html yok");
    fs::write(Path::new(&env::var("OUT_DIR").unwrap()).join("site.rs"), table).unwrap();

    let mut resource = winresource::WindowsResource::new();
    resource.set_icon("icon.ico").set("ProductName", title).set("FileDescription", title);
    resource.compile().expect("simge eklenemedi");
}

fn walk(root: &Path, folder: &Path, table: &mut String) {
    println!("cargo:rerun-if-changed={}", folder.display());
    let mut entries: Vec<_> = fs::read_dir(folder).unwrap().map(|entry| entry.unwrap().path()).collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            walk(root, &path, table);
        } else {
            let name = path.strip_prefix(root).unwrap().to_str().unwrap().replace('\\', "/");
            table.push_str(&format!("    ({name:?}, include_bytes!({:?})),\n", path.display().to_string()));
        }
    }
}
