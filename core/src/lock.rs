//! A password for a budget, the same lock as the C# Money Grove's: AES-256 (CBC) with an HMAC-SHA256 check,
//! with a key made from the password by PBKDF2 (SHA-256, 200,000 rounds). The file starts with a short plain
//! line, "MONEYGROVE LOCKED 1 id rounds", so a hint or remembered password on this computer can be found.

use aes::cipher::{block_padding::Pkcs7, BlockDecryptMut, BlockEncryptMut, KeyIvInit};
use hmac::{Hmac, Mac};
use sha2::Sha256;

const MAGIC: &str = "MONEYGROVE LOCKED 1";
pub const ROUNDS: u32 = 200_000;

/// The key a password makes, kept in memory while the budget is open (the password itself isn't).
#[derive(Clone, PartialEq, Eq)]
pub struct LockKey {
    pub salt: [u8; 16],
    pub enc: [u8; 32],
    pub mac: [u8; 32],
    pub rounds: u32,
}

impl std::fmt::Debug for LockKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("LockKey(..)")
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct WrongPassword;

/// A new key from a password, with a new salt.
pub fn new_key(password: &str) -> LockKey {
    let salt: [u8; 16] = rand::random();
    derive(password, salt, ROUNDS)
}

pub fn derive(password: &str, salt: [u8; 16], rounds: u32) -> LockKey {
    let mut bytes = [0u8; 64];
    pbkdf2::pbkdf2_hmac::<Sha256>(password.as_bytes(), &salt, rounds, &mut bytes);
    let mut enc = [0u8; 32];
    let mut mac = [0u8; 32];
    enc.copy_from_slice(&bytes[..32]);
    mac.copy_from_slice(&bytes[32..]);
    LockKey { salt, enc, mac, rounds }
}

pub fn is_locked(data: &[u8]) -> bool {
    data.len() > MAGIC.len() && &data[..MAGIC.len()] == MAGIC.as_bytes()
}

fn first_line(data: &[u8]) -> Option<(&str, usize)> {
    let nl = data.iter().position(|&b| b == b'\n')?;
    Some((std::str::from_utf8(&data[..nl]).ok()?, nl))
}

/// The budget id in a locked file's first line (for its hint or remembered password).
pub fn budget_id(data: &[u8]) -> Option<String> {
    if !is_locked(data) {
        return None;
    }
    let (line, _) = first_line(data)?;
    line.split(' ').nth(3).map(str::to_owned)
}

fn hmac(key: &[u8], data: &[u8]) -> [u8; 32] {
    let mut m = <Hmac<Sha256> as Mac>::new_from_slice(key).expect("any key length");
    m.update(data);
    m.finalize().into_bytes().into()
}

/// Locks a budget's text: the first line, then salt, iv, the encrypted text and the check.
pub fn seal(text: &str, key: &LockKey, budget_id: Option<&str>) -> Vec<u8> {
    let iv: [u8; 16] = rand::random();
    let cipher = cbc::Encryptor::<aes::Aes256>::new(&key.enc.into(), &iv.into()).encrypt_padded_vec_mut::<Pkcs7>(text.as_bytes());
    let id = budget_id.filter(|s| !s.is_empty()).unwrap_or("-");
    let mut body = format!("{MAGIC} {id} {}\n", key.rounds).into_bytes();
    body.extend_from_slice(&key.salt);
    body.extend_from_slice(&iv);
    body.extend_from_slice(&cipher);
    let check = hmac(&key.mac, &body);
    body.extend_from_slice(&check);
    body
}

/// The salt and rounds a locked file was made with, and where they start.
fn parts(data: &[u8]) -> Result<(usize, [u8; 16], u32), WrongPassword> {
    let (line, nl) = first_line(data).ok_or(WrongPassword)?;
    if data.len() < nl + 1 + 32 + 32 + 16 {
        return Err(WrongPassword);
    }
    let words: Vec<&str> = line.split(' ').collect();
    let rounds = words.get(4).and_then(|r| r.parse::<i64>().ok()).filter(|r| *r >= 1000).map_or(ROUNDS, |r| r as u32);
    let start = nl + 1;
    let mut salt = [0u8; 16];
    salt.copy_from_slice(&data[start..start + 16]);
    Ok((start, salt, rounds))
}

/// The key for this file from a password.
pub fn key_for(data: &[u8], password: &str) -> Result<LockKey, WrongPassword> {
    let (_, salt, rounds) = parts(data)?;
    Ok(derive(password, salt, rounds))
}

/// Does this key open this file?
pub fn fits(data: &[u8], key: &LockKey) -> bool {
    open(data, key).is_ok()
}

/// Unlocks a file's text. A wrong password or a damaged file is an error.
pub fn open(data: &[u8], key: &LockKey) -> Result<String, WrongPassword> {
    let (start, salt, _) = parts(data)?;
    if salt != key.salt {
        return Err(WrongPassword);
    }
    let mac_at = data.len() - 32;
    let want = hmac(&key.mac, &data[..mac_at]);
    let mut diff = 0u8;
    for i in 0..32 {
        diff |= want[i] ^ data[mac_at + i];
    }
    if diff != 0 {
        return Err(WrongPassword);
    }
    let mut iv = [0u8; 16];
    iv.copy_from_slice(&data[start + 16..start + 32]);
    let plain = cbc::Decryptor::<aes::Aes256>::new(&key.enc.into(), &iv.into())
        .decrypt_padded_vec_mut::<Pkcs7>(&data[start + 32..mac_at])
        .map_err(|_| WrongPassword)?;
    String::from_utf8(plain).map_err(|_| WrongPassword)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locks_and_opens() {
        let key = derive("Little bird sings", [7; 16], 1000);
        let sealed = seal("{\"Name\":\"My budget\"}", &key, Some("abc123"));
        assert!(is_locked(&sealed) && budget_id(&sealed).as_deref() == Some("abc123"));
        assert!(!String::from_utf8_lossy(&sealed).contains("My budget"));
        assert_eq!(open(&sealed, &key_for(&sealed, "Little bird sings").unwrap()).unwrap(), "{\"Name\":\"My budget\"}");
        assert!(open(&sealed, &key_for(&sealed, "little bird sings").unwrap()).is_err());
        let mut t = sealed.clone();
        let n = t.len();
        t[n - 40] ^= 1;
        assert!(open(&t, &key).is_err());
        assert_ne!(seal("x", &key, Some("a")), seal("x", &key, Some("a")));
    }
}
