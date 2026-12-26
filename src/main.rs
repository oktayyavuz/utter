//! Utter: tuşa basılı tut, konuş, bırak; söylediğin imlecin olduğu yere yazılır.
mod kayit;
mod kisayol;
mod kopru;
mod yaz;

use cxx_qt_lib::{QGuiApplication, QQmlApplicationEngine, QString, QUrl};
use std::{env, fs, io::{BufRead, BufReader, Write}, os::unix::net::{UnixListener, UnixStream}, path::{Path, PathBuf}, process::ExitCode, thread, time::Duration};

pub const KIMLIK: &str = "io.github.oktayyavuz.utter";
const YARDIM: &str = "Utter: tuşa basılı tut, konuş, bırak; söylediğin imlecin olduğu yere yazılır

  utter               arka planda başlat
  utter konus         dinlemeye başla; dinliyorsa bitir ve yaz
  utter iptal         yazmadan bırak
  utter kapat         arka plandan da çık
  utter tus-birak     Meta+H kısayolunu kaldır
  utter --surum";

fn soket() -> Option<PathBuf> { env::var_os("XDG_RUNTIME_DIR").map(|d| Path::new(&d).join("utter.sock")) }
fn gonder(m: &str) -> bool {
    let Some(mut s) = soket().and_then(|y| UnixStream::connect(y).ok()) else { return false };
    let _ = s.set_write_timeout(Some(Duration::from_secs(2)));
    writeln!(s, "{m}").is_ok()
}
/// Qt çizim yaparken güvenle çıkar: temizlik kancaları başka iş parçacığından çalıştırılmaz.
fn cik(k: i32) -> ! { unsafe extern "C" { fn _exit(k: i32) -> !; } unsafe { _exit(k) } }
fn dinle() {
    let Some(y) = soket() else { return };
    let _ = fs::remove_file(&y);
    let Ok(d) = UnixListener::bind(&y) else { return };
    thread::spawn(move || for s in d.incoming().flatten() {
        let _ = s.set_read_timeout(Some(Duration::from_secs(2)));
        let mut l = String::new();
        if BufReader::new(s).read_line(&mut l).is_err() { continue; }
        match l.trim() {
            "konus" => { kayit::bas(); kayit::birak() }
            "iptal" => kayit::iptal(),
            "kapat" => { kayit::iptal(); let _ = fs::remove_file(&y); cik(0) }
            _ => {}
        }
    });
}

fn main() -> ExitCode {
    let a = env::args().nth(1).unwrap_or_default();
    match a.as_str() {
        "" => {}
        "konus" | "iptal" | "kapat" => {
            if gonder(&a) || a == "kapat" { return ExitCode::SUCCESS }
            eprintln!("utter: arka planda çalışmıyor; önce `utter` ile başlat."); return ExitCode::FAILURE
        }
        "tus-birak" => return if kisayol::birak().is_ok() { ExitCode::SUCCESS } else { ExitCode::FAILURE },
        "--surum" | "--version" => { println!("utter {}", env!("CARGO_PKG_VERSION")); return ExitCode::SUCCESS }
        "-h" | "--yardim" | "--help" => { println!("{YARDIM}"); return ExitCode::SUCCESS }
        x => { eprintln!("Bilinmeyen komut: {x}\n\n{YARDIM}"); return ExitCode::FAILURE }
    }
    if gonder("yokla") { return ExitCode::SUCCESS; }
    dinle();
    // Oturum açılırken kısayol hizmeti geç gelebilir.
    thread::spawn(|| for i in 0.. {
        let Err(e) = kisayol::dinle(|b| if b { kayit::bas() } else { kayit::birak() }) else { return };
        if i == 20 { return eprintln!("utter: kısayol kaydedilemedi: {e}"); }
        thread::sleep(Duration::from_millis(500));
    });
    let mut app = QGuiApplication::new();
    QGuiApplication::set_desktop_file_name(&QString::from(KIMLIK));
    if let Some(a) = app.as_mut() { a.set_application_name(&QString::from("utter")); }
    let mut m = QQmlApplicationEngine::new();
    if let Some(m) = m.as_mut() { m.load(&QUrl::from("qrc:/qt/qml/utter/arayuz/Ana.qml")); }
    let kod = app.as_mut().map_or(1, |a| a.exec());
    if let Some(y) = soket() { let _ = fs::remove_file(y); }
    std::process::exit(kod);
}
