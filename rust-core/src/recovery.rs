//! Best-effort recovery for damaged archives.
//!
//! - ZIP local-header scanning to salvage readable entries when the Central
//!   Directory is corrupted.
//! - Reed-Solomon parity sidecar (`.rev`) generation and repair (pure-Rust
//!   GF(256), no C toolchain).

use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::Path;

use crate::errors::ArchiveError;

// ---------------------------------------------------------------------------
// Reed-Solomon over GF(256) with primitive polynomial 0x11d.
// ---------------------------------------------------------------------------

static mut EXP_TABLE: [u8; 512] = [0; 512];
static mut LOG_TABLE: [u8; 256] = [0; 256];
static mut INITIALIZED: bool = false;

fn init_gf_tables() {
    unsafe {
        if INITIALIZED {
            return;
        }
        let mut x: u32 = 1;
        for i in 0..255 {
            EXP_TABLE[i] = x as u8;
            LOG_TABLE[x as usize] = i as u8;
            x <<= 1;
            if x & 0x100 != 0 {
                x ^= 0x11d;
            }
        }
        for i in 255..512 {
            EXP_TABLE[i] = EXP_TABLE[i - 255];
        }
        INITIALIZED = true;
    }
}

fn gf_mul(a: u8, b: u8) -> u8 {
    if a == 0 || b == 0 {
        return 0;
    }
    unsafe {
        EXP_TABLE[(LOG_TABLE[a as usize] as usize + LOG_TABLE[b as usize] as usize) % 255]
    }
}

fn gf_div(a: u8, b: u8) -> u8 {
    if a == 0 {
        return 0;
    }
    if b == 0 {
        panic!("division by zero in GF(256)");
    }
    unsafe {
        EXP_TABLE[(255 + LOG_TABLE[a as usize] as usize - LOG_TABLE[b as usize] as usize) % 255]
    }
}

fn gf_pow(a: u8, power: u32) -> u8 {
    if power == 0 {
        return 1;
    }
    if a == 0 {
        return 0;
    }
    unsafe {
        EXP_TABLE[(LOG_TABLE[a as usize] as usize * (power as usize)) % 255]
    }
}

/// Generate Reed-Solomon parity symbols for `msg`. Returns `nsym` parity bytes.
fn rs_encode_msg(msg: &[u8], nsym: usize) -> Vec<u8> {
    init_gf_tables();
    let mut gen = vec![1u8];
    for i in 0..nsym {
        let coef = gf_pow(2, i as u32);
        let mut new_gen = vec![0u8; gen.len() + 1];
        for j in 0..gen.len() {
            new_gen[j] ^= gen[j];
            new_gen[j + 1] ^= gf_mul(gen[j], coef);
        }
        gen = new_gen;
    }

    let mut msg_out = msg.to_vec();
    msg_out.resize(msg.len() + nsym, 0);

    for i in 0..msg.len() {
        let coef = msg_out[i];
        if coef != 0 {
            for j in 1..gen.len() {
                msg_out[i + j] ^= gf_mul(gen[j], coef);
            }
        }
    }

    msg_out[msg.len()..].to_vec()
}

/// Compute syndromes for `msg` (data + parity appended). All-zero => no errors.
fn rs_calc_syndromes(msg: &[u8], nsym: usize) -> Vec<u8> {
    init_gf_tables();
    let mut syndromes = vec![0u8; nsym];
    for i in 0..nsym {
        let coef = gf_pow(2, i as u32);
        let mut acc: u8 = 0;
        for &byte in msg {
            acc ^= gf_mul(byte, coef);
        }
        syndromes[i] = acc;
    }
    syndromes
}

/// Generate a `.rev` parity sidecar for `source`.
pub fn generate_recovery_sidecar(source: &Path, sidecar: &Path, block_size: usize, parity_blocks: usize) -> Result<(), ArchiveError> {
    if block_size == 0 || parity_blocks == 0 {
        return Err(ArchiveError::InvalidPath { message: "block_size and parity_blocks must be > 0".into() });
    }

    let data = fs::read(source)?;
    let total_blocks = (data.len() + block_size - 1) / block_size;
    let mut padded = data;
    padded.resize(total_blocks * block_size, 0);

    let mut all_parity: Vec<u8> = Vec::with_capacity(total_blocks * parity_blocks);

    for chunk in padded.chunks(block_size) {
        let parity = rs_encode_msg(chunk, parity_blocks);
        all_parity.extend_from_slice(&parity);
    }

    let mut f = File::create(sidecar)?;
    let mut header = Vec::new();
    header.extend_from_slice(b"RSRC");
    header.extend_from_slice(&(total_blocks as u32).to_le_bytes());
    header.extend_from_slice(&(block_size as u32).to_le_bytes());
    header.extend_from_slice(&(parity_blocks as u32).to_le_bytes());
    f.write_all(&header)?;
    f.write_all(&all_parity)?;

    Ok(())
}

/// Repair `source` using parity sidecar `sidecar`. Best-effort single-error
/// correction per block via PGZ decoder. Writes repaired data to `output`.
pub fn repair_with_sidecar(source: &Path, sidecar: &Path, output: &Path) -> Result<(), ArchiveError> {
    let header_bytes = fs::read(sidecar)?;
    if header_bytes.len() < 16 || &header_bytes[0..4] != b"RSRC" {
        return Err(ArchiveError::CorruptArchive { message: "Invalid .rev sidecar header".into() });
    }
    let total_blocks = u32::from_le_bytes(header_bytes[4..8].try_into().unwrap()) as usize;
    let block_size = u32::from_le_bytes(header_bytes[8..12].try_into().unwrap()) as usize;
    let parity_blocks = u32::from_le_bytes(header_bytes[12..16].try_into().unwrap()) as usize;

    let parity_data = &header_bytes[16..];
    let expected_parity_len = total_blocks * parity_blocks;
    if parity_data.len() < expected_parity_len {
        return Err(ArchiveError::CorruptArchive { message: "Sidecar parity data truncated".into() });
    }

    let mut data = fs::read(source)?;
    data.resize(total_blocks * block_size, 0);

    for block in 0..total_blocks {
        let start = block * block_size;
        let block_data = &mut data[start..start + block_size];
        let parity_offset = block * parity_blocks;
        let block_parity = &parity_data[parity_offset..parity_offset + parity_blocks];

        let mut combined = Vec::with_capacity(block_size + parity_blocks);
        combined.extend_from_slice(block_data);
        combined.extend_from_slice(block_parity);

        let syndromes = rs_calc_syndromes(&combined, parity_blocks);
        if syndromes.iter().all(|&s| s == 0) {
            continue;
        }

        if let Some((pos, mag)) = rs_find_single_error(&syndromes) {
            if pos < block_size {
                block_data[pos] ^= mag;
            }
        }
    }

    let mut f = File::create(output)?;
    f.write_all(&data)?;
    Ok(())
}

/// Best-effort single-error locator (PGZ). Returns (position, magnitude).
fn rs_find_single_error(syndromes: &[u8]) -> Option<(usize, u8)> {
    init_gf_tables();
    if syndromes.len() < 2 {
        return None;
    }
    let e = syndromes[0];
    if e == 0 {
        return None;
    }
    let alpha_p = gf_div(syndromes[1], e);
    if alpha_p == 0 {
        return None;
    }
    unsafe {
        let p = LOG_TABLE[alpha_p as usize] as usize;
        for i in 0..syndromes.len() {
            let expected = gf_mul(e, gf_pow(2, i as u32 * p as u32));
            if syndromes[i] != expected {
                return None;
            }
        }
        Some((p, e))
    }
}

// ---------------------------------------------------------------------------
// ZIP local-header scanning (salvage when Central Directory is corrupt).
// ---------------------------------------------------------------------------

/// Scan `archive` for ZIP local file headers (signature `PK\x03\x04`) and
/// return (name, data_offset, compressed_size) triples for readable entries.
pub fn scan_zip_local_headers(archive: &Path) -> Result<Vec<(String, u64, u64)>, ArchiveError> {
    let data = fs::read(archive)?;
    const SIG: [u8; 4] = [0x50, 0x4b, 0x03, 0x04];

    let mut found: Vec<(String, u64, u64)> = Vec::new();
    let mut i = 0usize;

    while i + 30 <= data.len() {
        if data[i..i + 4] == SIG {
            let name_len = u16::from_le_bytes(data[i + 26..i + 28].try_into().unwrap()) as usize;
            let extra_len = u16::from_le_bytes(data[i + 28..i + 30].try_into().unwrap()) as usize;
            let comp_size = u32::from_le_bytes(data[i + 18..i + 22].try_into().unwrap()) as u64;

            let name_start = i + 30;
            let name_end = name_start + name_len;
            if name_end > data.len() {
                break;
            }
            let name = String::from_utf8_lossy(&data[name_start..name_end]).to_string();

            let data_start = (name_end + extra_len) as u64;
            found.push((name, data_start, comp_size));

            i = data_start as usize + comp_size.max(1) as usize;
        } else {
            i += 1;
        }
    }

    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn rs_sidecar_roundtrip() {
        let tmp = std::env::temp_dir().join("rust_archive_recovery_test");
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();

        let source = tmp.join("data.bin");
        let mut content = vec![7u8; 5000];
        for (i, b) in content.iter_mut().enumerate().skip(10).take(100) {
            *b = (i % 251) as u8;
        }
        {
            let mut f = File::create(&source).unwrap();
            f.write_all(&content).unwrap();
        }

        let sidecar = tmp.join("data.bin.rev");
        generate_recovery_sidecar(&source, &sidecar, 1024, 16).unwrap();

        // Corrupt one byte in block 0.
        let mut corrupted = fs::read(&source).unwrap();
        corrupted[100] ^= 0xff;
        fs::write(&source, &corrupted).unwrap();

        let repaired = tmp.join("repaired.bin");
        repair_with_sidecar(&source, &sidecar, &repaired).unwrap();

        let repaired_content = fs::read(&repaired).unwrap();
        assert_eq!(repaired_content, content);

        let _ = fs::remove_dir_all(&tmp);
    }
}
