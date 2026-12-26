//! Utter çekirdeği: ses örneklerini yerel Whisper sunucusuna verir, dönen metni temizler.
use serde_json::Value;
use std::{fs, io::{Read, Write}, net::{TcpStream, ToSocketAddrs}, path::PathBuf, time::Duration};

pub const HIZ: u32 = 16_000;

#[derive(Clone, Debug, PartialEq)]
pub struct Ayar { pub adres: String, pub yol: String, pub dil: String }
impl Default for Ayar {
    fn default() -> Self { Self { adres: "127.0.0.1:8178".into(), yol: "/v1/audio/transcriptions".into(), dil: "tr".into() } }
}
impl Ayar {
    /// `~/.config/utter/ayar.json`; dosya yoksa ya da bozuksa varsayılanlar.
    pub fn oku() -> Self {
        let d = std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".config"));
        fs::read_to_string(d.join("utter/ayar.json")).map_or_else(|_| Self::default(), |m| Self::coz(&m))
    }
    pub fn coz(m: &str) -> Self {
        let (v, b) = (serde_json::from_str::<Value>(m).unwrap_or_default(), Self::default());
        let al = |a: &str, y: String| v[a].as_str().filter(|s| !s.trim().is_empty()).map_or(y, |s| s.trim().to_string());
        Self { adres: al("adres", b.adres), yol: al("yol", b.yol), dil: al("dil", b.dil) }
    }
}

pub fn wav(s: &[i16]) -> Vec<u8> {
    let n = (s.len() * 2) as u32;
    let mut b = Vec::with_capacity(44 + n as usize);
    b.extend(b"RIFF"); b.extend((36 + n).to_le_bytes()); b.extend(b"WAVEfmt "); b.extend(16u32.to_le_bytes());
    b.extend(1u16.to_le_bytes()); b.extend(1u16.to_le_bytes()); b.extend(HIZ.to_le_bytes()); b.extend((HIZ * 2).to_le_bytes());
    b.extend(2u16.to_le_bytes()); b.extend(16u16.to_le_bytes()); b.extend(b"data"); b.extend(n.to_le_bytes());
    for x in s { b.extend(x.to_le_bytes()); }
    b
}
/// 0..1 arası ses yüksekliği; kulağın duyduğu gibi desibelle ölçülür.
pub fn seviye(s: &[i16]) -> f32 {
    if s.is_empty() { return 0.0; }
    let k = (s.iter().map(|x| (*x as f64 / 32768.0).powi(2)).sum::<f64>() / s.len() as f64).sqrt();
    ((20.0 * k.max(1e-6).log10() + 55.0) / 45.0).clamp(0.0, 1.0) as f32
}

pub fn cevir(a: &Ayar, s: &[i16]) -> Result<String, String> {
    const S: &str = "----utter-7c1f0b4e";
    let mut g = Vec::new();
    for (ad, d) in [("language", a.dil.as_str()), ("response_format", "json"), ("temperature", "0")] {
        g.extend(format!("--{S}\r\nContent-Disposition: form-data; name=\"{ad}\"\r\n\r\n{d}\r\n").bytes());
    }
    g.extend(format!("--{S}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"ses.wav\"\r\nContent-Type: audio/wav\r\n\r\n").bytes());
    g.extend(wav(s)); g.extend(format!("\r\n--{S}--\r\n").bytes());
    let yok = |_| "Whisper sunucusu yanıt vermiyor.".to_string();
    let hedef = a.adres.to_socket_addrs().map_err(|_| "Whisper adresi geçersiz.".to_string())?.next().ok_or("Whisper adresi geçersiz.")?;
    let mut c = TcpStream::connect_timeout(&hedef, Duration::from_secs(2)).map_err(yok)?;
    let _ = c.set_read_timeout(Some(Duration::from_secs(60))); let _ = c.set_write_timeout(Some(Duration::from_secs(10)));
    write!(c, "POST {} HTTP/1.0\r\nHost: {}\r\nConnection: close\r\nContent-Type: multipart/form-data; boundary={S}\r\nContent-Length: {}\r\n\r\n", a.yol, a.adres, g.len()).map_err(yok)?;
    c.write_all(&g).map_err(yok)?;
    let mut y = Vec::new(); c.read_to_end(&mut y).map_err(yok)?;
    yanit(&y)
}
fn yanit(y: &[u8]) -> Result<String, String> {
    let k = y.windows(4).position(|p| p == b"\r\n\r\n").ok_or("Whisper anlaşılmayan bir yanıt verdi.")?;
    let (bas, govde) = (String::from_utf8_lossy(&y[..k]).to_lowercase(), &y[k + 4..]);
    if !bas.split_whitespace().nth(1).is_some_and(|d| d == "200") { return Err("Whisper sesi çeviremedi.".into()); }
    let g = if bas.contains("transfer-encoding: chunked") { parcali(govde) } else { govde.to_vec() };
    let v: Value = serde_json::from_slice(&g).map_err(|_| "Whisper anlaşılmayan bir yanıt verdi.")?;
    Ok(temizle(v["text"].as_str().unwrap_or("")))
}
fn parcali(mut g: &[u8]) -> Vec<u8> {
    let mut o = Vec::new();
    while let Some(k) = g.windows(2).position(|p| p == b"\r\n") {
        let n = usize::from_str_radix(String::from_utf8_lossy(&g[..k]).split(';').next().unwrap_or("").trim(), 16).unwrap_or(0);
        if n == 0 || g.len() < k + 2 + n { break; }
        o.extend(&g[k + 2..k + 2 + n]); g = g.get(k + 4 + n..).unwrap_or(&[]);
    }
    o
}
/// Satırları birleştirir, klavyede olmayan işaretleri sadeleştirir, Whisper'ın sessizlikte uydurduğu cümleleri atar.
pub fn temizle(m: &str) -> String {
    let m: String = m.chars().filter_map(|c| Some(match c { '“' | '”' | '„' | '«' | '»' => '"', '’' | '‘' => '\'', '–' | '—' => '-', c if c.is_whitespace() => ' ', c if c.is_control() => return None, c => c })).collect();
    let m = m.replace('…', "...").split_whitespace().collect::<Vec<_>>().join(" ");
    let k = m.to_lowercase().replace('\u{307}', "");
    let k = k.trim_matches(|c: char| !c.is_alphanumeric());
    const UYDURMA: [&str; 7] = ["altyazı m.k", "izlediğiniz için teşekkür ederim", "izlediğiniz için teşekkürler", "abone olmayı unutmayın", "altyazı", "müzik", "sessizlik"];
    if k.is_empty() || UYDURMA.contains(&k) { String::new() } else { m }
}

#[cfg(test)]
mod testler {
    use super::*;
    #[test]
    fn wav_basligi() { let w = wav(&[1, -1, 3]); assert_eq!((&w[..4], w.len(), w[40]), (&b"RIFF"[..], 50, 6)); }
    #[test]
    fn metin_temizlenir() {
        assert_eq!(temizle(" Merhaba,\n “dünya”…  nasılsın? "), "Merhaba, \"dünya\"... nasılsın?");
        assert_eq!(temizle("Altyazı M.K."), ""); assert_eq!(temizle("[Müzik]"), ""); assert_eq!(temizle(" . "), "");
        assert_eq!(temizle("Müzik açar mısın?"), "Müzik açar mısın?");
        assert_eq!(temizle("İzlediğiniz için teşekkür ederim."), "");
    }
    #[test]
    fn yanitlar() {
        assert_eq!(yanit(b"HTTP/1.1 200 OK\r\nX: y\r\n\r\n{\"text\":\" selam\\n\"}").unwrap(), "selam");
        assert_eq!(yanit(b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n8\r\n{\"text\":\r\n5\r\n\"ab\"}\r\n0\r\n\r\n").unwrap(), "ab");
        assert!(yanit(b"HTTP/1.1 500 X\r\n\r\n{}").is_err() && yanit(b"").is_err());
    }
    #[test]
    fn ayar_eksikse_varsayilan() { let a = Ayar::coz(r#"{"dil":"en","adres":""}"#); assert_eq!((a.dil.as_str(), a.adres.as_str()), ("en", "127.0.0.1:8178")); assert_eq!(Ayar::coz("bozuk"), Ayar::default()); }
    #[test]
    fn seviye_araligi() { assert_eq!(seviye(&[0; 100]), 0.0); assert!(seviye(&[20000; 100]) > 0.95); assert!((0.2..0.8).contains(&seviye(&[500; 100]))); }
}
