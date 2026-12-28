use std::fs::File;
use std::io::Read;
use digest::Digest;
use crate::errors::ArchiveError;

#[derive(Clone, Debug, uniffi::Record)]
pub struct ChecksumResult {
    pub crc32: String,
    pub md5: String,
    pub sha1: String,
    pub sha256: String,
    pub sha512: String,
    pub blake3: String,
}

pub fn calculate_checksums(file_path: &str) -> Result<ChecksumResult, ArchiveError> {
    let mut file = File::open(file_path)?;
    let mut buffer = [0u8; 8192];

    let mut hasher_crc = crc32fast::Hasher::new();
    let mut hasher_md5 = md5::Md5::new();
    let mut hasher_sha1 = sha1::Sha1::new();
    let mut hasher_sha256 = sha2::Sha256::new();
    let mut hasher_sha512 = sha2::Sha512::new();
    let mut hasher_blake3 = blake3::Hasher::new();

    use sha1::Digest as Sha1Digest;

    loop {
        let count = file.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        let chunk = &buffer[..count];
        hasher_crc.update(chunk);
        hasher_md5.update(chunk);
        sha1::Digest::update(&mut hasher_sha1, chunk);
        sha2::Digest::update(&mut hasher_sha256, chunk);
        sha2::Digest::update(&mut hasher_sha512, chunk);
        hasher_blake3.update(chunk);
    }

    let crc_res = hasher_crc.finalize();
    let md5_res = hasher_md5.finalize();
    let sha1_res = hasher_sha1.finalize();
    let sha256_res = hasher_sha256.finalize();
    let sha512_res = hasher_sha512.finalize();
    let blake3_res = hasher_blake3.finalize();

    Ok(ChecksumResult {
        crc32: format!("{:08x}", crc_res),
        md5: format!("{:x}", md5_res),
        sha1: format!("{:x}", sha1_res),
        sha256: format!("{:x}", sha256_res),
        sha512: format!("{:x}", sha512_res),
        blake3: blake3_res.to_hex().to_string(),
    })
}
