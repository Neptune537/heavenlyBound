// src/cnc/big_archive.rs
//! Zero-Copy Reader for Command & Conquer Generals .BIG Archive Files (SAGE Engine)
//!
//! Header specification from C&C Generals `Win32BIGFileSystem.cpp`:
//! - [0..4]   Magic: "BIGF" or "BIG4"
//! - [4..8]   Archive file size (little-endian u32)
//! - [8..12]  Number of files (big-endian u32)
//! - [12..16] Directory header size (big-endian u32)
//! - Followed by entries:
//!   - 4 bytes: file_offset (big-endian u32)
//!   - 4 bytes: file_size (big-endian u32)
//!   - Null-terminated ASCII string: file_path

use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct BigEntry {
    pub path: String,
    pub offset: u32,
    pub size: u32,
}

#[derive(Debug)]
pub struct BigArchive {
    pub total_size: u32,
    pub entries: HashMap<String, BigEntry>,
}

impl BigArchive {
    pub const MAGIC_BIGF: [u8; 4] = *b"BIGF";
    pub const MAGIC_BIG4: [u8; 4] = *b"BIG4";

    /// Parse a .BIG archive from a byte slice (e.g. from memory-mapped file)
    pub fn parse(bytes: &[u8]) -> Result<Self, &'static str> {
        if bytes.len() < 16 {
            return Err("BIG file header too small (<16 bytes)");
        }

        let magic = &bytes[0..4];
        if magic != Self::MAGIC_BIGF && magic != Self::MAGIC_BIG4 {
            return Err("Invalid BIG file identifier (expected 'BIGF' or 'BIG4')");
        }

        let total_size = u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]);
        let num_files = u32::from_be_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]);
        let _header_size = u32::from_be_bytes([bytes[12], bytes[13], bytes[14], bytes[15]]);

        let mut entries = HashMap::with_capacity(num_files as usize);
        let mut cursor = 16usize;

        for _ in 0..num_files {
            if cursor + 8 > bytes.len() {
                return Err("Unexpected EOF while reading BIG directory entries");
            }

            let offset = u32::from_be_bytes([
                bytes[cursor],
                bytes[cursor + 1],
                bytes[cursor + 2],
                bytes[cursor + 3],
            ]);
            let size = u32::from_be_bytes([
                bytes[cursor + 4],
                bytes[cursor + 5],
                bytes[cursor + 6],
                bytes[cursor + 7],
            ]);
            cursor += 8;

            // Read null-terminated path
            let start_str = cursor;
            while cursor < bytes.len() && bytes[cursor] != 0 {
                cursor += 1;
            }

            if cursor >= bytes.len() {
                return Err("Unterminated string in BIG file directory");
            }

            let raw_path = std::str::from_utf8(&bytes[start_str..cursor])
                .map_err(|_| "Non-UTF8 path in BIG directory")?;
            cursor += 1; // skip null byte

            let norm_path = raw_path.replace('/', "\\").to_lowercase();
            entries.insert(
                norm_path.clone(),
                BigEntry {
                    path: raw_path.to_string(),
                    offset,
                    size,
                },
            );
        }

        Ok(BigArchive {
            total_size,
            entries,
        })
    }

    /// Extract a file slice from the memory buffer by its normalized path
    pub fn get_file<'a>(&self, bytes: &'a [u8], path: &str) -> Option<&'a [u8]> {
        let norm_path = path.replace('/', "\\").to_lowercase();
        let entry = self.entries.get(&norm_path)?;
        let start = entry.offset as usize;
        let end = start + (entry.size as usize);

        if end <= bytes.len() {
            Some(&bytes[start..end])
        } else {
            None
        }
    }
}
