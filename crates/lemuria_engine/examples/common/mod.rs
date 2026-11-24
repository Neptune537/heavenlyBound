use serde_json::{json, Value};
use std::{error::Error, fs, path::Path};

pub struct Glb {
    pub document: Value,
    pub binary: Vec<u8>,
}

impl Glb {
    pub fn read(path: &Path) -> Result<Self, Box<dyn Error>> {
        let bytes = fs::read(path)?;
        let word = |offset: usize| -> Result<usize, Box<dyn Error>> {
            let bytes = bytes.get(offset..offset + 4).ok_or("Truncated GLB")?;
            Ok(u32::from_le_bytes(bytes.try_into()?) as usize)
        };
        let json_start = 20;
        let json_end = json_start + word(12)?;
        let binary_start = json_end + 8;
        if bytes.get(..8) != Some(b"glTF\x02\x00\x00\x00")
            || word(8)? != bytes.len()
            || bytes.get(16..20) != Some(b"JSON")
            || bytes.get(json_end + 4..binary_start) != Some(b"BIN\0")
            || binary_start + word(json_end)? != bytes.len()
        {
            return Err("Expected a glTF 2.0 binary with one JSON and one BIN chunk".into());
        }
        Ok(Self {
            document: serde_json::from_slice(&bytes[json_start..json_end])?,
            binary: bytes[binary_start..].to_vec(),
        })
    }

    pub fn write(self, path: &Path) -> Result<(), Box<dyn Error>> {
        let mut document = self.document;
        if document["buffers"][0]["byteLength"].as_u64().unwrap_or(0) < self.binary.len() as u64 {
            document["buffers"][0]["byteLength"] = json!(self.binary.len());
        }
        let mut metadata = serde_json::to_vec(&document)?;
        metadata.resize(metadata.len().next_multiple_of(4), b' ');
        let mut output = b"glTF\x02\x00\x00\x00".to_vec();
        let length = |size: usize| -> Result<[u8; 4], Box<dyn Error>> {
            Ok(u32::try_from(size)?.to_le_bytes())
        };
        output.extend(length(28 + metadata.len() + self.binary.len())?);
        output.extend(length(metadata.len())?);
        output.extend(b"JSON");
        output.extend(metadata);
        output.extend(length(self.binary.len())?);
        output.extend(b"BIN\0");
        output.extend(self.binary);
        fs::write(path, output)?;
        Ok(())
    }
}
