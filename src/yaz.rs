//! Metni odaktaki pencereye tuş tuş yazar (KWin'in sahte girdi protokolü, 6. sürüm). Panoya dokunmaz.
use std::{thread::sleep, time::Duration};
use wayland_client::{Connection, Dispatch, Proxy, QueueHandle, globals::{GlobalListContents, registry_queue_init}, protocol::wl_registry};

mod girdi {
    use wayland_client;
    pub mod __interfaces {
        use wayland_client::backend as wayland_backend;
        wayland_scanner::generate_interfaces!("protokol/fake-input.xml");
    }
    use self::__interfaces::*;
    wayland_scanner::generate_client_code!("protokol/fake-input.xml");
}
use girdi::org_kde_kwin_fake_input::OrgKdeKwinFakeInput as Girdi;

struct H;
impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for H {
    fn event(_: &mut Self, _: &wl_registry::WlRegistry, _: wl_registry::Event, _: &GlobalListContents, _: &Connection, _: &QueueHandle<Self>) {}
}
impl Dispatch<Girdi, ()> for H {
    fn event(_: &mut Self, _: &Girdi, _: <Girdi as Proxy>::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {}
}
fn harf(c: char) -> u32 {
    match c {
        'ı' => 0x2b9, 'İ' => 0x2a9, 'ş' => 0x2ba, 'Ş' => 0x2aa, 'ğ' => 0x2bb, 'Ğ' => 0x2ab,
        c if (c as u32) < 0x100 => c as u32,
        c => 0x0100_0000 | c as u32,
    }
}
pub fn yaz(m: &str) -> Result<(), String> {
    let hata = |e: String| format!("Yazılamadı: {e}");
    let hat = Connection::connect_to_env().map_err(|e| hata(e.to_string()))?;
    let (genel, mut sira) = registry_queue_init::<H>(&hat).map_err(|e| hata(e.to_string()))?;
    let g: Girdi = genel.bind(&sira.handle(), 6..=6, ()).map_err(|_| "KWin yazma izni vermedi. Utter'ı kur.sh ile kur.".to_string())?;
    g.authenticate("Utter".into(), "Konuştuğunu yazar".into());
    // Kısayolun tuşları hâlâ basılıysa harfler başka kısayolları tetiklemesin.
    for t in [125, 126, 29, 97, 56, 42, 54] { g.keyboard_key(t, 0); }
    sira.roundtrip(&mut H).map_err(|e| hata(e.to_string()))?;
    for (i, c) in m.chars().enumerate() {
        g.keyboard_keysym(harf(c), 1); g.keyboard_keysym(harf(c), 0);
        let _ = hat.flush(); sleep(Duration::from_millis(if i % 16 == 15 { 8 } else { 2 }));
    }
    sira.roundtrip(&mut H).map_err(|e| hata(e.to_string()))?;
    Ok(())
}
