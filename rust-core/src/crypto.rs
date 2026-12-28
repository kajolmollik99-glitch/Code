//! AES-256 encryption helpers for ZIP and 7Z entries.
//!
//! Pure-Rust AES-256-CBC implemented manually on top of `aes::Aes256` block
//! operations (no `cipher` padding trait, no C toolchain).

use aes::{Block, Aes256};
use aes::cipher::{BlockDecrypt, BlockEncrypt, KeyInit};
use aes::cipher::generic_array::GenericArray;
use sha2::{Digest, Sha256};

const BLOCK: usize = 16;

/// Derive a 32-byte AES-256 key from a password using SHA-256.
pub fn derive_key(password: &[u8]) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(password);
    hasher.finalize().into()
}

/// PKCS7-pad `data` to a multiple of 16 bytes.
fn pkcs7_pad(data: &[u8]) -> Vec<u8> {
    let pad = BLOCK - (data.len() % BLOCK);
    let mut out = data.to_vec();
    out.extend(std::iter::repeat(pad as u8).take(pad));
    out
}

/// Remove PKCS7 padding. Returns error if padding is invalid.
fn pkcs7_unpad(data: &[u8]) -> Result<Vec<u8>, crate::errors::ArchiveError> {
    if data.is_empty() || data.len() % BLOCK != 0 {
        return Err(crate::errors::ArchiveError::WrongPassword { message: "invalid ciphertext length".into() });
    }
    let pad = *data.last().ok_or_else(|| crate::errors::ArchiveError::WrongPassword { message: "empty ciphertext".into() })? as usize;
    if pad == 0 || pad > BLOCK {
        return Err(crate::errors::ArchiveError::WrongPassword { message: "invalid padding".into() });
    }
    if data[data.len() - pad..].iter().any(|&b| b != pad as u8) {
        return Err(crate::errors::ArchiveError::WrongPassword { message: "invalid padding".into() });
    }
    Ok(data[..data.len() - pad].to_vec())
}

/// Encrypt `plaintext` with AES-256-CBC.
/// Returns `iv (16 bytes) || ciphertext`.
pub fn aes256_cbc_encrypt_with_iv(key: &[u8; 32], plaintext: &[u8]) -> Result<Vec<u8>, crate::errors::ArchiveError> {
    // Deterministic IV derived from key + content (no rand dependency).
    let mut iv = [0u8; BLOCK];
    let mut h = Sha256::new();
    h.update(key);
    h.update(plaintext);
    iv.copy_from_slice(&h.finalize()[..BLOCK]);

    let mut cipher = Aes256::new_from_slice(key).expect("AES-256 key must be 32 bytes");
    let padded = pkcs7_pad(plaintext);
    let mut out = iv.to_vec();
    let mut prev = iv;

    for chunk in padded.chunks(BLOCK) {
        let mut block = GenericArray::from([0u8; BLOCK]);
        block.copy_from_slice(chunk);
        for i in 0..BLOCK {
            block[i] ^= prev[i];
        }
        cipher.encrypt_block(&mut block);
        out.extend_from_slice(&block);
        prev = block.into(); // GenericArray -> [u8; 16]
    }

    Ok(out)
}

/// Decrypt `iv_plus_ciphertext` (first 16 bytes = IV) with AES-256-CBC.
pub fn aes256_cbc_decrypt(key: &[u8; 32], iv_plus_ct: &[u8]) -> Result<Vec<u8>, crate::errors::ArchiveError> {
    if iv_plus_ct.len() < BLOCK {
        return Err(crate::errors::ArchiveError::Io { message: "ciphertext too short for IV".into() });
    }
    let (iv, ct) = iv_plus_ct.split_at(BLOCK);
    if ct.len() % BLOCK != 0 {
        return Err(crate::errors::ArchiveError::WrongPassword { message: "ciphertext is not block-aligned".into() });
    }

    let mut cipher = Aes256::new_from_slice(key).expect("AES-256 key must be 32 bytes");
    let mut prev: [u8; BLOCK] = iv.try_into().unwrap();
    let mut out = Vec::with_capacity(ct.len());

    for chunk in ct.chunks(BLOCK) {
        let mut block = GenericArray::from([0u8; BLOCK]);
        block.copy_from_slice(chunk);
        cipher.decrypt_block(&mut block);
        for i in 0..BLOCK {
            block[i] ^= prev[i];
        }
        out.extend_from_slice(&block);
        prev = chunk.try_into().unwrap();
    }

    pkcs7_unpad(&out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aes_roundtrip() {
        let key = derive_key(b"correct horse battery staple");
        let plaintext = b"The quick brown fox jumps over the lazy dog.";
        let enc = aes256_cbc_encrypt_with_iv(&key, plaintext).unwrap();
        let dec = aes256_cbc_decrypt(&key, &enc).unwrap();
        assert_eq!(dec, plaintext);
    }

    #[test]
    fn wrong_password_fails() {
        let key1 = derive_key(b"password one");
        let key2 = derive_key(b"password two");
        let enc = aes256_cbc_encrypt_with_iv(&key1, b"secret data").unwrap();
        let res = aes256_cbc_decrypt(&key2, &enc);
        assert!(res.is_err());
    }
}
