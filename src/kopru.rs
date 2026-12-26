//! Rust ile QML arasındaki tek nesne.
use core::pin::Pin;
use cxx_qt::Threading;
use cxx_qt_lib::QString;
use serde_json::Value;
use std::sync::Mutex;

#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }
    unsafe extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qml_singleton]
        type Arka = super::ArkaRust;
        #[qsignal]
        fn olay(self: Pin<&mut Arka>, veri: QString);
        #[qinvokable]
        fn iptal(self: Pin<&mut Arka>);
        #[qinvokable]
        fn bitir(self: Pin<&mut Arka>);
        /// Haberleri almaya başlar.
        #[qinvokable]
        fn hazir(self: Pin<&mut Arka>);
    }
    impl cxx_qt::Threading for Arka {}
}
#[derive(Default)]
pub struct ArkaRust;

type Yayici = Box<dyn Fn(String) + Send>;
static YAYICI: Mutex<Option<Yayici>> = Mutex::new(None);
pub fn yay(v: Value) { if let Ok(y) = YAYICI.lock() { if let Some(f) = y.as_ref() { f(v.to_string()); } } }

impl ffi::Arka {
    fn iptal(self: Pin<&mut Self>) { std::thread::spawn(crate::kayit::iptal); }
    fn bitir(self: Pin<&mut Self>) { std::thread::spawn(crate::kayit::bas); }
    fn hazir(self: Pin<&mut Self>) {
        let t = self.qt_thread();
        *YAYICI.lock().unwrap() = Some(Box::new(move |s| { let _ = t.queue(move |a| a.olay(QString::from(&s))); }));
    }
}
