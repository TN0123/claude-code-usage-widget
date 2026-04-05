use aes::cipher::{block_padding::NoPadding, BlockDecryptMut, KeyIvInit};
use std::collections::HashMap;
use std::path::PathBuf;
use std::process::Command;

type Aes128CbcDec = cbc::Decryptor<aes::Aes128>;

fn chrome_cookies_db() -> PathBuf {
    dirs::home_dir()
        .unwrap_or_default()
        .join("Library/Application Support/Google/Chrome/Default/Cookies")
}

fn get_chrome_password() -> Result<String, String> {
    let output = Command::new("security")
        .args([
            "find-generic-password",
            "-w",
            "-s",
            "Chrome Safe Storage",
            "-a",
            "Chrome",
        ])
        .output()
        .map_err(|e| format!("Failed to run security command: {}", e))?;

    if !output.status.success() {
        return Err("Could not read Chrome Safe Storage from Keychain".to_string());
    }

    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

fn derive_key(password: &str) -> [u8; 16] {
    let mut key = [0u8; 16];
    pbkdf2::pbkdf2_hmac::<sha1::Sha1>(password.as_bytes(), b"saltysalt", 1003, &mut key);
    key
}

fn decrypt_cookie(encrypted: &[u8], key: &[u8; 16]) -> Option<String> {
    // Must start with "v10"
    if encrypted.len() <= 3 || &encrypted[..3] != b"v10" {
        return None;
    }

    let ciphertext = &encrypted[3..];
    if ciphertext.is_empty() || ciphertext.len() % 16 != 0 {
        return None;
    }

    let iv = [b' '; 16];
    let mut buf = ciphertext.to_vec();

    let decrypted = Aes128CbcDec::new(key.into(), &iv.into())
        .decrypt_padded_mut::<NoPadding>(&mut buf)
        .ok()?;

    // Skip first 32 bytes (SHA-256 hash prepended by newer Chrome)
    if decrypted.len() <= 32 {
        return None;
    }

    let payload = &decrypted[32..];

    // Remove PKCS7 padding
    let pad_len = *payload.last()? as usize;
    if pad_len == 0 || pad_len > 16 || pad_len > payload.len() {
        return None;
    }

    if payload[payload.len() - pad_len..]
        .iter()
        .any(|&b| b as usize != pad_len)
    {
        return None;
    }

    let value = &payload[..payload.len() - pad_len];
    String::from_utf8(value.to_vec()).ok()
}

pub fn get_claude_cookies() -> Result<HashMap<String, String>, String> {
    let db_path = chrome_cookies_db();
    if !db_path.exists() {
        return Err("Chrome cookies database not found. Make sure Google Chrome is installed.".to_string());
    }

    // Copy to temp file to avoid locking issues with Chrome
    let tmp = std::env::temp_dir().join("claude-usage-widget-cookies.db");
    std::fs::copy(&db_path, &tmp)
        .map_err(|e| format!("Failed to copy cookies DB: {}", e))?;

    let password = get_chrome_password()?;
    let key = derive_key(&password);

    let conn = rusqlite::Connection::open_with_flags(
        &tmp,
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
    )
    .map_err(|e| format!("Failed to open cookies DB: {}", e))?;

    let mut stmt = conn
        .prepare("SELECT name, encrypted_value FROM cookies WHERE host_key LIKE '%claude.ai%'")
        .map_err(|e| format!("SQL error: {}", e))?;

    let mut cookies = HashMap::new();
    let rows = stmt
        .query_map([], |row| {
            let name: String = row.get(0)?;
            let encrypted: Vec<u8> = row.get(1)?;
            Ok((name, encrypted))
        })
        .map_err(|e| format!("Query error: {}", e))?;

    for row in rows {
        if let Ok((name, encrypted)) = row {
            if let Some(value) = decrypt_cookie(&encrypted, &key) {
                cookies.insert(name, value);
            }
        }
    }

    let _ = std::fs::remove_file(&tmp);

    if cookies.is_empty() {
        return Err(
            "No claude.ai cookies found. Log into claude.ai in Chrome first.".to_string(),
        );
    }

    Ok(cookies)
}
