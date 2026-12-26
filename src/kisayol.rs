//! Genel kısayol: KGlobalAccel'e D-Bus üzerinden kaydolur, basmayı da bırakmayı da dinler.
use ordered_stream::OrderedStreamExt;
use zbus::{MatchRule, MessageStream, block_on, connection::Connection};

const HIZMET: &str = "org.kde.kglobalaccel";
/// Meta+H; Sistem Ayarları > Kısayollar'dan değiştirilebilir.
const TUS: i32 = 0x1000_0000 | 0x48;

fn kimlik() -> Vec<&'static str> { vec![crate::KIMLIK, "konus", "Utter", "Basılı tut ve konuş"] }
fn cagir<T, Y>(hat: &Connection, uye: &str, govde: T) -> zbus::Result<Y>
where T: serde::Serialize + zbus::zvariant::DynamicType, Y: serde::de::DeserializeOwned + zbus::zvariant::Type {
    block_on(hat.call_method(Some(HIZMET), "/kglobalaccel", Some("org.kde.KGlobalAccel"), uye, &govde))?.body().deserialize::<Y>()
}
pub fn dinle(olay: impl Fn(bool)) -> zbus::Result<()> {
    let hat = &block_on(Connection::session())?;
    cagir::<_, ()>(hat, "doRegister", (kimlik(),))?;
    let bos = if cagir::<_, bool>(hat, "isGlobalShortcutAvailable", (TUS, crate::KIMLIK))? { vec![TUS] } else { vec![] };
    let _: Vec<i32> = cagir(hat, "setShortcut", (kimlik(), vec![TUS], 8u32))?;
    let _: Vec<i32> = cagir(hat, "setShortcut", (kimlik(), bos, 2u32))?;
    let yol: zbus::OwnedObjectPath = cagir(hat, "getComponent", (crate::KIMLIK,))?;
    let kural = MatchRule::builder().msg_type(zbus::message::Type::Signal).interface("org.kde.kglobalaccel.Component").path(yol).build()?;
    let mut l = block_on(MessageStream::for_match_rule(kural, hat, None))?;
    while let Some(m) = block_on(l.next()) {
        let m = m?;
        let basildi = match m.header().member().map(|u| u.to_string()).as_deref() { Some("globalShortcutPressed") => true, Some("globalShortcutReleased") => false, _ => continue };
        if m.body().deserialize::<(String, String, i64)>().is_ok_and(|(_, e, _)| e == "konus") { olay(basildi); }
    }
    Ok(())
}
pub fn birak() -> zbus::Result<()> { let hat = &block_on(Connection::session())?; let _: bool = cagir(hat, "unregister", (crate::KIMLIK, "konus"))?; Ok(()) }
