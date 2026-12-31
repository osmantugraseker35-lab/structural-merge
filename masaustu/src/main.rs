//! Derlenmiş sayfayı kendi penceresinde açan kabuk. Sayfaya bilgisayara erişen hiçbir köprü açılmaz.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod net;
// Güncelleme modülü başlatıcıyla ortaktır, burada hepsi kullanılmaz.
#[allow(dead_code)]
mod update;

use std::borrow::Cow;
use std::io::Write;
use std::path::PathBuf;

use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoop};
use tao::platform::windows::IconExtWindows;
use tao::window::{Icon, WindowBuilder};
use wry::http::{Request, Response};
use wry::{NewWindowResponse, WebContext, WebViewBuilder};

use net::wide;

include!(concat!(env!("OUT_DIR"), "/site.rs"));

const NAME: &str = env!("CARGO_PKG_NAME");
const TITLE: &str = env!("APP_TITLE");

type Reply = Response<Cow<'static, [u8]>>;

fn main() {
    // Güncelleme, yeni dosyayı yerine koymadan önce açılıp açılmadığına böyle bakar.
    if std::env::args().any(|arg| arg == "--denetle") {
        return;
    }
    // Başlatıcı programın açık olduğunu bu addan anlar.
    unsafe {
        let name = wide(&format!("osmantugraseker35-lab-acik-{NAME}"));
        windows_sys::Win32::System::Threading::CreateMutexW(std::ptr::null(), 0, name.as_ptr());
    }
    let exe = std::env::current_exe().ok();
    if let Err(error) = run(exe.clone()) {
        if let Some(exe) = &exe
            && update::rollback(exe)
        {
            let _ = std::process::Command::new(exe).spawn();
            return;
        }
        message(&format!(
            "Pencere açılamadı.\n\nBu program Microsoft Edge WebView2 ister. Windows 11'de hazır gelir, Windows 10'da \
             https://go.microsoft.com/fwlink/p/?LinkId=2124703 adresinden kurulabilir.\n\nAyrıntı: {error}"
        ));
    }
}

fn run(exe: Option<PathBuf>) -> Result<(), Box<dyn std::error::Error>> {
    let event_loop = EventLoop::new();
    let window = WindowBuilder::new()
        .with_title(TITLE)
        .with_window_icon(Icon::from_resource(1, None).ok())
        .with_inner_size(LogicalSize::new(1280.0, 820.0))
        .build(&event_loop)?;

    // Kayıtlar exe nereden açılırsa açılsın aynı yerde durur.
    let data = std::env::var_os("LOCALAPPDATA").map(|local| PathBuf::from(local).join("osmantugraseker35-lab").join(NAME));
    let mut context = WebContext::new(data);
    let origin = format!("http://{NAME}.localhost/");
    let popup_origin = origin.clone();
    let webview = WebViewBuilder::new_with_web_context(&mut context)
        .with_asynchronous_custom_protocol(NAME.into(), |_, request, responder| {
            let path = asset_path(&request);
            let prefix = env!("APP_REMOTE_PREFIX");
            match path.strip_prefix(prefix) {
                Some(rest) if !prefix.is_empty() => {
                    let url = format!("{}{rest}", env!("APP_REMOTE_URL"));
                    std::thread::spawn(move || {
                        let mut body = Vec::new();
                        responder.respond(match net::get(&url, &mut body) {
                            Ok(()) => reply(&path, Cow::Owned(body)),
                            // İnternet yoksa derleme anındaki kopya verilir.
                            Err(_) => asset(&path),
                        });
                    });
                }
                _ => responder.respond(asset(&path)),
            }
        })
        .with_url(format!("{NAME}://localhost/index.html"))
        .with_clipboard(true)
        .with_hotkeys_zoom(true)
        .with_navigation_handler(move |url| inside(&url, &origin) || open_outside(&url))
        .with_new_window_req_handler(move |url, _| {
            if inside(&url, &popup_origin) {
                return NewWindowResponse::Allow;
            }
            open_outside(&url);
            NewWindowResponse::Deny
        })
        .build(&window)?;

    // Güncellemeye her açılışta bir kez, arayüzü bekletmeden ve sessizce bakılır.
    if let Some(exe) = exe {
        std::thread::spawn(move || {
            update::cleanup(NAME, &exe);
            let mut fetch = |url: &str, sink: &mut dyn Write| net::get(url, sink);
            let _ = update::update(NAME, &exe, env!("CARGO_PKG_VERSION"), &mut fetch, &update::starts);
        });
    }

    event_loop.run(move |event, _, control| {
        *control = ControlFlow::Wait;
        let _ = &webview;
        if let Event::WindowEvent { event: WindowEvent::CloseRequested, .. } = event {
            *control = ControlFlow::Exit;
        }
    })
}

fn inside(url: &str, origin: &str) -> bool {
    url.starts_with(origin) || url.starts_with("blob:") || url.starts_with("data:") || url.starts_with("about:")
}

/// Dış bağlantılar kullanıcının tarayıcısında açılır; dosya ve başka şemalar açılmaz.
/// Gezinmeyi durdurmak için hep `false` döner.
fn open_outside(url: &str) -> bool {
    if url.starts_with("https://") || url.starts_with("http://") || url.starts_with("mailto:") {
        unsafe {
            windows_sys::Win32::UI::Shell::ShellExecuteW(
                std::ptr::null_mut(),
                wide("open").as_ptr(),
                wide(url).as_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                1,
            );
        }
    }
    false
}

fn asset_path(request: &Request<Vec<u8>>) -> String {
    let mut path = decode(request.uri().path().trim_start_matches('/'));
    if path.is_empty() || path.ends_with('/') {
        path.push_str("index.html");
    }
    path
}

fn decode(path: &str) -> String {
    let bytes = path.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let hex = bytes.get(i + 1..i + 3).filter(|_| bytes[i] == b'%');
        match hex.and_then(|h| u8::from_str_radix(std::str::from_utf8(h).ok()?, 16).ok()) {
            Some(byte) => {
                out.push(byte);
                i += 3;
            }
            None => {
                out.push(bytes[i]);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Yalnızca exe'nin içine gömülü dosyalar verilir.
fn asset(path: &str) -> Reply {
    let find = |name: &str| FILES.iter().find(|(file, _)| *file == name);
    let empty = |status: u16| Response::builder().status(status);
    match find(path) {
        Some((_, body)) => reply(path, Cow::Borrowed(*body)),
        // "en" gibi sonunda eğik çizgi olmayan klasör adresleri.
        None if find(&format!("{path}/index.html")).is_some() => {
            empty(301).header("Location", format!("/{path}/")).body(Cow::Borrowed(&[][..])).unwrap()
        }
        None => empty(404).body(Cow::Borrowed(&[][..])).unwrap(),
    }
}

fn reply(path: &str, body: Cow<'static, [u8]>) -> Reply {
    let mime = match path.rsplit('.').next().unwrap_or("") {
        "html" => "text/html; charset=utf-8",
        "js" | "mjs" => "text/javascript; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "json" => "application/json",
        "wasm" => "application/wasm",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "woff2" => "font/woff2",
        "txt" | "py" | "sql" => "text/plain; charset=utf-8",
        "xml" => "application/xml",
        "zip" => "application/zip",
        "gz" => "application/gzip",
        _ => "application/octet-stream",
    };
    Response::builder().header("Content-Type", mime).body(body).unwrap()
}

fn message(text: &str) {
    unsafe {
        windows_sys::Win32::UI::WindowsAndMessaging::MessageBoxW(std::ptr::null_mut(), wide(text).as_ptr(), wide(TITLE).as_ptr(), 0x10);
    }
}
