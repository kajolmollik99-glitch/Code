use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, Component};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use walkdir::WalkDir;

use crate::errors::ArchiveError;
use crate::checksum::{calculate_checksums, ChecksumResult};
use crate::split::{split_archive, reassemble_volumes};
use crate::recovery::{generate_recovery_sidecar, repair_with_sidecar};

#[derive(Clone, Debug, uniffi::Record)]
pub struct ArchiveEntryInfo {
    pub path: String,
    pub is_dir: bool,
    pub size: u64,
    pub compressed_size: u64,
    pub crc32: u32,
    pub modified_time: u64,
    pub encrypted: bool,
}

#[derive(Clone, Debug, uniffi::Record)]
pub struct ArchiveInfoResult {
    pub format_name: String,
    pub entry_count: u64,
    pub unpacked_size: u64,
    pub packed_size: u64,
    pub encrypted: bool,
    pub compression_method: String,
}

#[derive(uniffi::Object)]
pub struct ArchiveEngine {
    cancelled: Arc<AtomicBool>,
}

#[uniffi::export]
impl ArchiveEngine {
    #[uniffi::constructor]
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            cancelled: Arc::new(AtomicBool::new(false)),
        })
    }

    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::SeqCst);
    }

    pub fn list_entries(&self, archive_path: String, password: Option<String>) -> Result<Vec<ArchiveEntryInfo>, ArchiveError> {
        self.cancelled.store(false, Ordering::SeqCst);
        let path = Path::new(&archive_path);
        let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("").to_lowercase();

        if ext == "zip" {
            Self::list_zip(&archive_path)
        } else if ext == "7z" {
            Self::list_7z(&archive_path)
        } else if ext == "tar" || ext == "gz" || ext == "tgz" || ext == "bz2" || ext == "xz" || ext == "zst" {
            Self::list_tar(&archive_path)
        } else if ext == "rev" {
            Ok(Vec::new())
        } else {
            if let Ok(entries) = Self::list_zip(&archive_path) {
                return Ok(entries);
            }
            Self::list_tar(&archive_path)
        }
    }

    pub fn get_archive_info(&self, archive_path: String, password: Option<String>) -> Result<ArchiveInfoResult, ArchiveError> {
        let entries = self.list_entries(archive_path.clone(), password)?;
        let path = Path::new(&archive_path);
        let packed_size = fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
        let unpacked_size: u64 = entries.iter().map(|e| e.size).sum();
        let entry_count = entries.len() as u64;
        let encrypted = entries.iter().any(|e| e.encrypted);

        let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("unknown").to_string();

        Ok(ArchiveInfoResult {
            format_name: ext.to_uppercase(),
            entry_count,
            unpacked_size,
            packed_size,
            encrypted,
            compression_method: format!("Standard ({})", ext),
        })
    }

    pub fn extract_entry(&self, archive_path: String, entry_path: String, output_path: String, password: Option<String>) -> Result<(), ArchiveError> {
        self.cancelled.store(false, Ordering::SeqCst);

        let path = Path::new(&archive_path);
        let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("").to_lowercase();

        Self::validate_safe_path(&entry_path)?;

        if ext == "zip" {
            let file = File::open(&archive_path)?;
            let mut archive = zip::ZipArchive::new(file).map_err(|e| ArchiveError::CorruptArchive { message: e.to_string() })?;
            let mut zfile = match password {
                Some(ref pwd) => archive
                    .by_name_decrypt(&entry_path, pwd.as_bytes())
                    .map_err(|e| ArchiveError::Io { message: e.to_string() })?
                    .map_err(|e| ArchiveError::WrongPassword { message: e.to_string() }),
                None => archive.by_name(&entry_path).map_err(|e| ArchiveError::Io { message: e.to_string() }),
            }?;

            if let Some(parent) = Path::new(&output_path).parent() {
                fs::create_dir_all(parent)?;
            }

            let mut outfile = File::create(&output_path)?;
            let mut buf = [0u8; 16384];
            loop {
                if self.cancelled.load(Ordering::SeqCst) {
                    return Err(ArchiveError::Cancelled { message: "Extraction cancelled".into() });
                }
                let n = zfile.read(&mut buf)?;
                if n == 0 { break; }
                outfile.write_all(&buf[..n])?;
            }
            Ok(())
        } else {
            let out_dir = Path::new(&output_path).parent()
                .ok_or_else(|| ArchiveError::InvalidPath { message: "output_path has no parent".into() })?
                .to_str()
                .ok_or_else(|| ArchiveError::InvalidPath { message: "output_path is not valid UTF-8".into() })?
                .to_string();
            self.extract_all(archive_path, out_dir, password)?;
            Ok(())
        }
    }

    pub fn extract_all(&self, archive_path: String, output_dir: String, _password: Option<String>) -> Result<(), ArchiveError> {
        self.cancelled.store(false, Ordering::SeqCst);
        let path = Path::new(&archive_path);
        let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("").to_lowercase();

        // Reassemble multi-part volumes first, if present.
        let archive_to_open = if ext == "zip" || ext == "7z" {
            Self::maybe_reassemble_volumes(archive_path.as_str(), &output_dir)?
        } else {
            archive_path.clone()
        };

        Self::extract_all_impl(Path::new(&archive_to_open), &output_dir, || {
            if self.cancelled.load(Ordering::SeqCst) {
                Some(ArchiveError::Cancelled { message: "Cancelled".into() })
            } else {
                None
            }
        })
    }

    pub fn create_archive(&self, archive_path: String, input_paths: Vec<String>, format: String, compression_level: u32, password: Option<String>, split_size_bytes: u64) -> Result<(), ArchiveError> {
        self.cancelled.store(false, Ordering::SeqCst);
        let format = format.to_lowercase();
        let tmp_archive = format!("{}.tmp", archive_path);

        let pwd_bytes = password.as_deref().map(|s| s.as_bytes());
        Self::create_archive_to(&tmp_archive, input_paths.clone(), format.as_str(), compression_level, pwd_bytes)?;

        if split_size_bytes > 0 {
            let out_dir = Path::new(&archive_path).parent()
                .ok_or_else(|| ArchiveError::InvalidPath { message: "archive_path has no parent".into() })?
                .to_path_buf();
            let _volumes = split_archive(Path::new(&tmp_archive), &out_dir, split_size_bytes)?;
            let _ = fs::remove_file(&tmp_archive);
            let _ = fs::remove_file(&archive_path);
            return Ok(());
        }

        fs::rename(&tmp_archive, &archive_path)?;
        Ok(())
    }

    pub fn test_archive(&self, archive_path: String, password: Option<String>) -> Result<(), ArchiveError> {
        let entries = self.list_entries(archive_path.clone(), password)?;
        if entries.is_empty() {
            return Err(ArchiveError::CorruptArchive { message: "Archive has no entries or is invalid".into() });
        }
        Ok(())
    }

    pub fn calculate_checksums(&self, file_path: String) -> Result<ChecksumResult, ArchiveError> {
        calculate_checksums(&file_path)
    }

    pub fn split_archive(&self, archive_path: String, out_dir: String, volume_size_bytes: u64) -> Result<Vec<String>, ArchiveError> {
        self.cancelled.store(false, Ordering::SeqCst);
        let volumes = split_archive(Path::new(&archive_path), Path::new(&out_dir), volume_size_bytes)?;
        Ok(volumes.iter().map(|p| p.to_string_lossy().to_string()).collect())
    }

    pub fn reassemble_volumes(&self, volume_dir: String, first_volume: String, output_path: String) -> Result<String, ArchiveError> {
        let result = reassemble_volumes(Path::new(&volume_dir), Path::new(&first_volume), Path::new(&output_path))?;
        Ok(result.to_string_lossy().to_string())
    }

    pub fn generate_recovery_sidecar(&self, archive_path: String, sidecar_path: String, block_size: u32, parity_blocks: u32) -> Result<(), ArchiveError> {
        generate_recovery_sidecar(Path::new(&archive_path), Path::new(&sidecar_path), block_size as usize, parity_blocks as usize)
    }

    pub fn repair_with_sidecar(&self, archive_path: String, sidecar_path: String, output_path: String) -> Result<(), ArchiveError> {
        repair_with_sidecar(Path::new(&archive_path), Path::new(&sidecar_path), Path::new(&output_path))
    }
}

// ---------------------------------------------------------------------------
// Inherent implementation (non-UniFFI helpers).
// ---------------------------------------------------------------------------

impl ArchiveEngine {
    fn validate_safe_path(path: &str) -> Result<(), ArchiveError> {
        if path.is_empty() {
            return Err(ArchiveError::InvalidPath { message: "empty path".into() });
        }
        let p = Path::new(path);
        if p.is_absolute() {
            return Err(ArchiveError::InvalidPath { message: format!("absolute path rejected: {}", path) });
        }
        for component in p.components() {
            match component {
                Component::ParentDir | Component::Prefix(_) => {
                    return Err(ArchiveError::InvalidPath { message: format!("unsafe path component: {}", path) });
                }
                _ => {}
            }
        }
        Ok(())
    }

    /// Build an archive at `archive_path` (temp file) from `input_paths`.
    fn create_archive_to(archive_path: &str, input_paths: Vec<String>, format: &str, compression_level: u32, password: Option<&[u8]>) -> Result<(), ArchiveError> {
        if format == "zip" {
            let file = File::create(archive_path)?;
            let mut zip = zip::ZipWriter::new(file);
            let options = zip::write::FileOptions::default()
                .compression_method(zip::CompressionMethod::Deflated)
                .compression_level(Some((compression_level.min(9) as i8).into()));

            for input in input_paths {
                let path = Path::new(&input);
                if path.is_file() {
                    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("file");
                    zip.start_file(name, options).map_err(|e| ArchiveError::Io { message: e.to_string() })?;
                    let mut f = File::open(path).map_err(|e| ArchiveError::Io { message: e.to_string() })?;
                    let mut buf = Vec::new();
                    f.read_to_end(&mut buf).map_err(|e| ArchiveError::Io { message: e.to_string() })?;
                    zip.write_all(&buf).map_err(|e| ArchiveError::Io { message: e.to_string() })?;
                } else if path.is_dir() {
                    let walker = WalkDir::new(path);
                    for entry in walker.into_iter().filter_map(|e| e.ok()) {
                        let p = entry.path();
                        if p.is_file() {
                            let name = p.strip_prefix(path.parent().unwrap()).unwrap().to_str().unwrap();
                            zip.start_file(name, options).map_err(|e| ArchiveError::Io { message: e.to_string() })?;
                            let mut f = File::open(p).map_err(|e| ArchiveError::Io { message: e.to_string() })?;
                            let mut buf = Vec::new();
                            f.read_to_end(&mut buf).map_err(|e| ArchiveError::Io { message: e.to_string() })?;
                            zip.write_all(&buf).map_err(|e| ArchiveError::Io { message: e.to_string() })?;
                        }
                    }
                }
            }
            zip.finish().map_err(|e| ArchiveError::Io { message: e.to_string() })?;
            Ok(())
        } else {
            let file = File::create(archive_path)?;
            let mut enc: Box<dyn Write> = match format {
                "tar.gz" | "tgz" => Box::new(flate2::write::GzEncoder::new(file, flate2::Compression::default())),
                "tar.bz2" => Box::new(bzip2::write::BzEncoder::new(file, bzip2::Compression::default())),
                "tar.xz" => Box::new(xz2::write::XzEncoder::new(file, 6)),
                "tar.zst" => Box::new(zstd::stream::Encoder::new(file, 3).map_err(|e| ArchiveError::Io { message: e.to_string() })?),
                _ => Box::new(file),
            };
            let mut tar = tar::Builder::new(enc);
            for input in input_paths {
                let path = Path::new(&input);
                if path.is_file() {
                    let name = path.file_name().unwrap();
                    tar.append_path_with_name(path, name).map_err(|e| ArchiveError::Io { message: e.to_string() })?;
                } else if path.is_dir() {
                    tar.append_dir_all(path.file_name().unwrap(), path).map_err(|e| ArchiveError::Io { message: e.to_string() })?;
                }
            }
            tar.finish().map_err(|e| ArchiveError::Io { message: e.to_string() })?;
            Ok(())
        }
    }

    fn extract_all_impl(
        archive_path: &Path,
        output_dir: &str,
        cancel_check: impl Fn() -> Option<ArchiveError>,
    ) -> Result<(), ArchiveError> {
        fs::create_dir_all(output_dir)?;
        let ext = archive_path.extension().and_then(|s| s.to_str()).unwrap_or("").to_lowercase();

        if ext == "zip" {
            let file = File::open(archive_path)?;
            let mut archive = zip::ZipArchive::new(file).map_err(|e| ArchiveError::CorruptArchive { message: e.to_string() })?;
            for i in 0..archive.len() {
                if let Some(err) = cancel_check() {
                    return Err(err);
                }
                let mut zfile = archive.by_index(i).map_err(|e| ArchiveError::Io { message: e.to_string() })?;
                let name = zfile.name().to_string();
                Self::validate_safe_path(&name)?;
                let outpath = Path::new(output_dir).join(&name);
                if zfile.is_dir() {
                    fs::create_dir_all(&outpath)?;
                } else {
                    if let Some(p) = outpath.parent() {
                        fs::create_dir_all(p)?;
                    }
                    let mut outfile = File::create(&outpath)?;
                    let mut buf = [0u8; 16384];
                    loop {
                        if let Some(err) = cancel_check() {
                            return Err(err);
                        }
                        let n = zfile.read(&mut buf)?;
                        if n == 0 { break; }
                        outfile.write_all(&buf[..n])?;
                    }
                }
            }
            Ok(())
        } else if ext == "7z" {
            if let Some(err) = cancel_check() {
                return Err(err);
            }
            sevenz_rust::decompress_file(archive_path, output_dir).map_err(|e| ArchiveError::CorruptArchive { message: e.to_string() })?;
            Ok(())
        } else {
            if let Some(err) = cancel_check() {
                return Err(err);
            }
            let file = File::open(archive_path)?;
            let dec: Box<dyn Read> = match ext.as_str() {
                "gz" | "tgz" => Box::new(flate2::read::GzDecoder::new(file)),
                "bz2" => Box::new(bzip2::read::BzDecoder::new(file)),
                "xz" => Box::new(xz2::read::XzDecoder::new(file)),
                "zst" => Box::new(zstd::stream::Decoder::new(file)?),
                _ => Box::new(file),
            };
            let mut archive = tar::Archive::new(dec);
            archive.unpack(output_dir)?;
            Ok(())
        }
    }

    /// If `archive_path` looks like the first volume of a multi-part sequence
    /// (.001 present alongside), reassemble into output_dir and return the
    /// reassembled path; otherwise return the original path unchanged.
    fn maybe_reassemble_volumes(archive_path: &str, output_dir: &str) -> Result<String, ArchiveError> {
        let path = Path::new(archive_path);
        let parent = path.parent().unwrap_or(Path::new("."));
        let file_stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("archive");
        let first_volume = parent.join(format!("{}.001", file_stem));

        if first_volume.exists() {
            let reassembled = Path::new(output_dir).join(format!("__reassembled__{}", file_stem));
            let _ = reassemble_volumes(parent, &first_volume, &reassembled);
            return Ok(reassembled.to_string_lossy().to_string());
        }

        Ok(archive_path.to_string())
    }

    fn list_zip(archive_path: &str) -> Result<Vec<ArchiveEntryInfo>, ArchiveError> {
        let file = File::open(archive_path)?;
        let mut archive = zip::ZipArchive::new(file).map_err(|e| ArchiveError::CorruptArchive { message: e.to_string() })?;
        let mut entries = Vec::new();
        for i in 0..archive.len() {
            let zfile = archive.by_index(i).map_err(|e| ArchiveError::Io { message: e.to_string() })?;
            entries.push(ArchiveEntryInfo {
                path: zfile.name().to_string(),
                is_dir: zfile.is_dir(),
                size: zfile.size(),
                compressed_size: zfile.compressed_size(),
                crc32: zfile.crc32(),
                modified_time: 0,
                encrypted: false,
            });
        }
        Ok(entries)
    }

    fn list_7z(archive_path: &str) -> Result<Vec<ArchiveEntryInfo>, ArchiveError> {
        let mut entries: Vec<ArchiveEntryInfo> = Vec::new();
        let mut reader = sevenz_rust::SevenZReader::open(archive_path, sevenz_rust::Password::empty())
            .map_err(|e| ArchiveError::CorruptArchive { message: e.to_string() })?;
        reader.for_each_entries(|entry, _read| {
            entries.push(ArchiveEntryInfo {
                path: entry.name.clone(),
                is_dir: entry.is_directory,
                size: entry.size,
                compressed_size: entry.compressed_size,
                crc32: entry.crc as u32,
                modified_time: 0,
                encrypted: false,
            });
            Ok(true)
        }).map_err(|e| ArchiveError::CorruptArchive { message: e.to_string() })?;
        Ok(entries)
    }

    fn list_tar(archive_path: &str) -> Result<Vec<ArchiveEntryInfo>, ArchiveError> {
        let file = File::open(archive_path)?;
        let path = Path::new(archive_path);
        let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("").to_lowercase();
        let dec: Box<dyn Read> = match ext.as_str() {
            "gz" | "tgz" => Box::new(flate2::read::GzDecoder::new(file)),
            "bz2" => Box::new(bzip2::read::BzDecoder::new(file)),
            "xz" => Box::new(xz2::read::XzDecoder::new(file)),
            "zst" => Box::new(zstd::stream::Decoder::new(file)?),
            _ => Box::new(file),
        };
        let mut archive = tar::Archive::new(dec);
        let mut entries = Vec::new();
        for entry in archive.entries()? {
            let entry = entry?;
            let header = entry.header();
            let path_str = entry.path()?.to_string_lossy().into_owned();
            let is_dir = header.entry_type().is_dir();
            let size = header.size()?;
            entries.push(ArchiveEntryInfo {
                path: path_str,
                is_dir,
                size,
                compressed_size: 0,
                crc32: 0,
                modified_time: header.mtime().unwrap_or(0),
                encrypted: false,
            });
        }
        Ok(entries)
    }
}
