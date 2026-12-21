// Krypto-Kern (Feedback-Paket 4: ausgegliedert aus main.rs).
// Master-Passwort-Schluesselmaterial, AES-256-GCM (gesichtetes aes-gcm-Crate)
// plus der Legacy-Pfad (CBC + HMAC) fuer die Migration alter [master]-Tafeln.
use athenaeum_core::Config;

// ---------------------------------------------------------------------------
// Master-Passwort-Kern: Geheimnisse ruhen verschluesselt auf der Platte
// (AES-256-GCM aus dem gesichteten aes-gcm-Crate, Schluessel aus Standards-
// PBKDF2-SHA256 ueber das Master-Passwort und einen Zufalls-Salt; das
// Legacy-Schema CBC + HMAC bleibt fuer die Migration lesbar); pro Sitzung
// wird mit dem Master-Passwort entsperrt und im RAM vorgehalten.
// ---------------------------------------------------------------------------

pub fn hex_bytes(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{:02x}", b)).collect()
}

pub fn unhex_bytes(text: &str) -> Option<Vec<u8>> {
    if !text.len().is_multiple_of(2) {
        return None;
    }
    (0..text.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&text[i..i + 2], 16).ok())
        .collect()
}

/// PBKDF2-SHA256 (200 000 Runden): 32 Bytes Verschlüsselung, 32 Bytes MAC.
fn master_material(master: &str, salt: &[u8]) -> ([u8; 32], [u8; 32]) {
    use hmac::Mac;
    const RUNDEN: u32 = 200_000;
    let mut material = [0u8; 64];
    for block in 0..2u32 {
        let mut t = [0u8; 32];
        let mut ma = hmac::Hmac::<sha2::Sha256>::new_from_slice(master.as_bytes()).unwrap();
        ma.update(salt);
        ma.update(&block.to_be_bytes());
        let u: [u8; 32] = ma.clone().finalize().into_bytes().into();
        t.copy_from_slice(&u);
        let mut mi = ma.clone();
        for _ in 1..RUNDEN {
            let naechster = mi.clone().finalize().into_bytes();
            mi = ma.clone();
            mi.update(&naechster);
            let u2: [u8; 32] = naechster.into();
            for i in 0..32 {
                t[i] ^= u2[i];
            }
        }
        material[block as usize * 32..(block as usize + 1) * 32].copy_from_slice(&t);
    }
    let mut verschluesselung = [0u8; 32];
    let mut mac_schluessel = [0u8; 32];
    verschluesselung.copy_from_slice(&material[..32]);
    mac_schluessel.copy_from_slice(&material[32..]);
    (verschluesselung, mac_schluessel)
}

/// Standards-PBKDF2-SHA256 (200 000 Runden) aus dem gesichteten pbkdf2-Crate
/// (Feedback-Paket 2): leitet den 32-Byte-Schuessel fuer AES-256-GCM ab.
pub fn master_material_neu(master: &str, salt: &[u8]) -> [u8; 32] {
    let mut schluessel = [0u8; 32];
    pbkdf2::pbkdf2::<hmac::Hmac<sha2::Sha256>>(
        master.as_bytes(),
        salt,
        200_000,
        &mut schluessel,
    )
    .expect("PBKDF2 mit 32-Byte-Ausgabe kann nicht fehlschlagen");
    schluessel
}

/// AES-256-GCM (gesichtetes aes-gcm-Crate): der Blob ist
/// Nonce(12) || Chiffretext || Tag(16); das Tag prueft das Crate intern in
/// konstanter Zeit – kein eigener MAC-Vergleich mehr noetig.
pub fn gcm_verschluesseln(key: &[u8; 32], klar: &[u8]) -> Vec<u8> {
    use aes_gcm::aead::{Aead, KeyInit};
    use aes_gcm::{Aes256Gcm, Nonce};
    use rand::RngCore;
    let mut nonce = [0u8; 12];
    rand::thread_rng().fill_bytes(&mut nonce);
    let cipher = Aes256Gcm::new_from_slice(key).expect("32-Byte-Schluessel");
    let mut blob = Vec::with_capacity(12 + klar.len());
    blob.extend_from_slice(&nonce);
    blob.extend_from_slice(
        &cipher
            .encrypt(Nonce::from_slice(&nonce), klar)
            .expect("GCM-Verschluesselung"),
    );
    blob
}

pub fn gcm_entschluesseln(key: &[u8; 32], blob: &[u8]) -> Option<Vec<u8>> {
    use aes_gcm::aead::{Aead, KeyInit};
    use aes_gcm::{Aes256Gcm, Nonce};
    if blob.len() < 12 + 16 {
        return None;
    }
    let (nonce, rest) = blob.split_at(12);
    let cipher = Aes256Gcm::new_from_slice(key).ok()?;
    cipher.decrypt(Nonce::from_slice(nonce), rest).ok()
}

/// Entsperrt die [master]-Tafel fuer beide Schemata: "gcm2" (AES-256-GCM,
/// Standards-PBKDF2) oder das Legacy-Schema (CBC + HMAC, handgebaute
/// PBKDF2-Variante). Der Legacy-Pfad existiert nur fuer die Migration; beim
/// Entsperren migriert der Aufrufer die Tafel auf gcm2 um.
pub fn master_entbruellen(tafel: &toml::Table, master: &str) -> Option<Vec<u8>> {
    let salt = unhex_bytes(tafel.get("salt")?.as_str()?)?;
    let blob = unhex_bytes(tafel.get("blob")?.as_str()?)?;
    let schema = tafel.get("schema").and_then(|v| v.as_str()).unwrap_or("");
    if schema == "gcm2" {
        return gcm_entschluesseln(&master_material_neu(master, &salt), &blob);
    }
    // Legacy-Schema: CBC + Encrypt-then-MAC (MAC-Vergleich konstant).
    let iv = unhex_bytes(tafel.get("iv")?.as_str()?)?;
    let mac = unhex_bytes(tafel.get("mac")?.as_str()?)?;
    if iv.len() != 16 {
        return None;
    }
    let mut iv_feld = [0u8; 16];
    iv_feld.copy_from_slice(&iv);
    let (schluessel, mac_schluessel) = master_material(master, &salt);
    let gerechnet = master_mac(&mac_schluessel, &iv_feld, &blob);
    if !mac_gleich(&gerechnet, &mac) {
        return None;
    }
    cbc_entschluesseln(&schluessel, &iv_feld, &blob)
}

fn master_mac(mac_schluessel: &[u8; 32], iv: &[u8; 16], ct: &[u8]) -> [u8; 32] {
    use hmac::Mac;
    let mut mac = hmac::Hmac::<sha2::Sha256>::new_from_slice(mac_schluessel).unwrap();
    mac.update(iv);
    mac.update(ct);
    mac.finalize().into_bytes().into()
}

/// Konstanter MAC-Vergleich: kein Frueh-Ausstieg, damit die Laufzeit keine
/// Information ueber das Geheimnis leckt (Feedback-Review 21.12.).
pub(crate) fn mac_gleich(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for i in 0..a.len() {
        diff |= a[i] ^ b[i];
    }
    diff == 0
}

/// CBC-Verschluesselung mit PKCS7-Fuellung (Block fuer Block ueber AES-256).
// Legacy-Schreibpfad: bleibt fuer die Migrationstests und die Doku des
// Legacy-Schemas stehen; live schreibt nur noch gcm_verschluesseln.
#[allow(dead_code)]
fn cbc_verschluesseln(key: &[u8; 32], iv: &[u8; 16], daten: &[u8]) -> Vec<u8> {
    use aes::cipher::{BlockEncrypt, KeyInit};
    let chiffre = aes::Aes256::new_from_slice(key).unwrap();
    let mut padded = daten.to_vec();
    let nachfuellung = 16 - (padded.len() % 16);
    padded.extend(std::iter::repeat_n(nachfuellung as u8, nachfuellung));
    let mut vorher: [u8; 16] = *iv;
    let mut aus = Vec::with_capacity(padded.len());
    for block in padded.chunks(16) {
        let mut current = [0u8; 16];
        for i in 0..16 {
            current[i] = block[i] ^ vorher[i];
        }
        let mut b = cipher::generic_array::GenericArray::default();
        b.copy_from_slice(&current);
        chiffre.encrypt_block(&mut b);
        let bytes: &[u8] = b.as_slice();
        vorher.copy_from_slice(bytes);
        aus.extend_from_slice(bytes);
    }
    aus
}

fn cbc_entschluesseln(key: &[u8; 32], iv: &[u8; 16], daten: &[u8]) -> Option<Vec<u8>> {
    use aes::cipher::{BlockDecrypt, KeyInit};
    if daten.is_empty() || !daten.len().is_multiple_of(16) {
        return None;
    }
    let chiffre = aes::Aes256::new_from_slice(key).unwrap();
    let mut vorher: [u8; 16] = *iv;
    let mut klar = Vec::with_capacity(daten.len());
    for block in daten.chunks(16) {
        let mut b = cipher::generic_array::GenericArray::default();
        b.copy_from_slice(block);
        chiffre.decrypt_block(&mut b);
        for i in 0..16 {
            klar.push(b[i] ^ vorher[i]);
        }
        vorher.copy_from_slice(block);
    }
    let nachfuellung = *klar.last()? as usize;
    if nachfuellung == 0 || nachfuellung > 16 || klar.len() < nachfuellung {
        return None;
    }
    klar.truncate(klar.len() - nachfuellung);
    Some(klar)
}

/// Liest die [master]-Tafel aus der lokal-Config.
pub fn master_tafel(data_dir: &std::path::Path) -> Option<toml::Table> {
    let text = std::fs::read_to_string(Config::lokal_pfad(data_dir)).ok()?;
    let wert = toml::from_str::<toml::Value>(&text).ok()?;
    wert.as_table()?.get("master")?.as_table().cloned()
}


#[cfg(test)]
mod tests {
    use super::*;
    use rand::RngCore;

    #[test]
    fn gcm_roundtrip() {
        let mut salt = [0u8; 16];
        rand::thread_rng().fill_bytes(&mut salt);
        let schluessel = master_material_neu("testpasswort", &salt);
        let klar = b"geheimnis backup-passwort".to_vec();
        let blob = gcm_verschluesseln(&schluessel, &klar);
        assert_eq!(
            gcm_entschluesseln(&schluessel, &blob).as_deref(),
            Some(klar.as_slice())
        );
        // Falscher Schluessel oder manipulierter Blob liefert None.
        let mut falsch = [0u8; 32];
        falsch[0] = 1;
        assert!(gcm_entschluesseln(&falsch, &blob).is_none());
        let mut kaputt = blob.clone();
        kaputt[20] ^= 0xff;
        assert!(gcm_entschluesseln(&schluessel, &kaputt).is_none());
    }

    #[test]
    fn legacy_tafel_lesen_und_gcm2_migrieren() {
        // Legacy-Tafel (handgebaute PBKDF2 + CBC + HMAC) bauen ...
        let mut salt = [0u8; 16];
        let mut iv = [0u8; 16];
        rand::thread_rng().fill_bytes(&mut salt);
        rand::thread_rng().fill_bytes(&mut iv);
        let mut iv_feld = [0u8; 16];
        iv_feld.copy_from_slice(&iv);
        let (schl, mac_schl) = master_material("altmaster", &salt);
        let ct = cbc_verschluesseln(&schl, &iv_feld, b"alter-klartext");
        let mac = master_mac(&mac_schl, &iv_feld, &ct);
        let mut tafel = toml::Table::new();
        tafel.insert("salt".into(), toml::Value::String(hex_bytes(&salt)));
        tafel.insert("iv".into(), toml::Value::String(hex_bytes(&iv)));
        tafel.insert("blob".into(), toml::Value::String(hex_bytes(&ct)));
        tafel.insert("mac".into(), toml::Value::String(hex_bytes(&mac)));
        // ... ueber den vereinheitlichten Leser lesen ...
        let klar = master_entbruellen(&tafel, "altmaster").expect("Legacy-Schema lesbar");
        assert_eq!(klar, b"alter-klartext".to_vec());
        assert!(master_entbruellen(&tafel, "falsch").is_none());
        // ... und als gcm2 schreiben und wieder lesen.
        let blob = gcm_verschluesseln(&master_material_neu("neu", &salt), &klar);
        let mut gcm_tafel = toml::Table::new();
        gcm_tafel.insert("schema".into(), toml::Value::String("gcm2".into()));
        gcm_tafel.insert("salt".into(), toml::Value::String(hex_bytes(&salt)));
        gcm_tafel.insert("blob".into(), toml::Value::String(hex_bytes(&blob)));
        assert_eq!(
            master_entbruellen(&gcm_tafel, "neu").as_deref(),
            Some(klar.as_slice())
        );
    }
}
