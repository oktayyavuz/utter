//! Mikrofon yalnız tuş basılıyken (ya da kısa dokunuşla açılan eller serbest kipte) dinlenir; ses diske yazılmaz.
use crate::{kopru::yay, yaz};
use serde_json::json;
use std::{io::Read, process::{Child, Command, Stdio}, sync::{Arc, Mutex, atomic::{AtomicU64, Ordering}}, thread, time::{Duration, Instant}};
use utter_cekirdek::{Ayar, HIZ, cevir, seviye};

/// Bundan kısa basış eller serbest kipe geçirir.
const DOKUNUS: Duration = Duration::from_millis(350);
const EN_UZUN: Duration = Duration::from_secs(180);

struct Kayit { no: u64, surec: Child, ses: Arc<Mutex<Vec<i16>>>, bas: Instant, serbest: bool }
static KAYIT: Mutex<Option<Kayit>> = Mutex::new(None);
static NO: AtomicU64 = AtomicU64::new(0);

fn suruyor(no: u64) -> bool { KAYIT.lock().unwrap().as_ref().is_some_and(|k| k.no == no) }

pub fn bas() {
    let mut k = KAYIT.lock().unwrap();
    if k.is_some() { drop(k); return bitir(); }
    // UTTER_KAYNAK: testlerde mikrofon yerine ham ses dosyası
    let mut c = match std::env::var_os("UTTER_KAYNAK") {
        Some(d) => { let mut c = Command::new("sh"); c.arg("-c").arg("cat \"$0\"; exec sleep 600").arg(d); c }
        None => { let mut c = Command::new("pw-record"); c.args(["--raw", "--format=s16", "--channels=1", "--latency=20ms", &format!("--rate={HIZ}"), "-"]); c }
    };
    let mut surec = match c.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn() { Ok(s) => s, Err(_) => return yay(json!({ "o": "hata", "m": "Mikrofon açılamadı: pw-record yok." })) };
    let (no, ses, mut cikis) = (NO.fetch_add(1, Ordering::Relaxed) + 1, Arc::new(Mutex::new(Vec::new())), surec.stdout.take().unwrap());
    *k = Some(Kayit { no, surec, ses: ses.clone(), bas: Instant::now(), serbest: false });
    drop(k);
    yay(json!({ "o": "basla" }));
    let s = ses.clone();
    thread::spawn(move || {
        let mut b = [0u8; 1600]; let mut dolu = 0;
        while let Ok(n) = cikis.read(&mut b[dolu..]) {
            if n == 0 { break; }
            dolu += n; if dolu < b.len() { continue; }
            dolu = 0;
            let p: Vec<i16> = b.chunks_exact(2).map(|x| i16::from_le_bytes([x[0], x[1]])).collect();
            if suruyor(no) { yay(json!({ "o": "seviye", "v": seviye(&p) })); }
            s.lock().unwrap().extend(p);
        }
    });
    // Konuşurken o ana kadarki metin de görünür.
    thread::spawn(move || { let a = Ayar::oku(); let b = Instant::now(); loop {
        thread::sleep(Duration::from_millis(900));
        if !suruyor(no) { return; }
        if b.elapsed() > EN_UZUN { return bitir(); }
        let p = ses.lock().unwrap().clone();
        if p.len() < HIZ as usize / 2 { continue; }
        // Uzun konuşmada yalnız son bölüm çevrilir, sunucu yorulmaz.
        let son = &p[p.len().saturating_sub(HIZ as usize * 20)..];
        if let Ok(m) = cevir(&a, son) { if suruyor(no) && !m.is_empty() { yay(json!({ "o": "ara", "m": m })); } }
    } });
}
pub fn birak() {
    let mut k = KAYIT.lock().unwrap();
    let Some(x) = k.as_mut() else { return };
    if x.serbest { return; }
    if x.bas.elapsed() < DOKUNUS { x.serbest = true; drop(k); return yay(json!({ "o": "serbest" })); }
    drop(k); bitir();
}
pub fn iptal() { if let Some(mut k) = KAYIT.lock().unwrap().take() { let _ = k.surec.kill(); let _ = k.surec.wait(); yay(json!({ "o": "kapat" })); } }
fn bitir() {
    // Son hece kesilmesin.
    thread::sleep(Duration::from_millis(160));
    let Some(mut k) = KAYIT.lock().unwrap().take() else { return };
    let _ = k.surec.kill(); let _ = k.surec.wait();
    let ses = std::mem::take(&mut *k.ses.lock().unwrap());
    if ses.len() < HIZ as usize / 4 { return yay(json!({ "o": "hata", "m": "Mikrofondan ses gelmedi." })); }
    yay(json!({ "o": "ceviriyor" }));
    thread::spawn(move || yay(match cevir(&Ayar::oku(), &ses) {
        Ok(m) if m.is_empty() => json!({ "o": "hata", "m": "Konuşma duyulmadı." }),
        Ok(m) => match yaz::yaz(&format!("{m} ")) { Ok(()) => json!({ "o": "metin", "m": m }), Err(e) => json!({ "o": "hata", "m": e }) },
        Err(e) => json!({ "o": "hata", "m": e }),
    }));
}
