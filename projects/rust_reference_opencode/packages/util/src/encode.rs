use base64::{engine::general_purpose, Engine as _};
use sha2::{Digest, Sha256};
use std::num::Wrapping;

pub fn base64_encode(value: &str) -> String {
    general_purpose::URL_SAFE_NO_PAD.encode(value.as_bytes())
}

pub fn base64_decode(value: &str) -> Result<String, Box<dyn std::error::Error>> {
    let bytes = general_purpose::URL_SAFE_NO_PAD.decode(value)?;
    Ok(String::from_utf8(bytes)?)
}

pub fn hash(content: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(content.as_bytes());
    let result = hasher.finalize();
    format!("{:x}", result)
}

pub fn checksum(content: &str) -> String {
    let mut hash = Wrapping(0x811c9dc5u32);
    for ch in content.chars() {
        hash ^= Wrapping(ch as u32);
        hash = hash * Wrapping(0x01000193u32);
    }
    format!("{:x}", hash.0)
}
