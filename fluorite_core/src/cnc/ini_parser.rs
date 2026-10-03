// src/cnc/ini_parser.rs
//! SAGE Engine INI Parser for Command & Conquer Generals
//!
//! Parses C&C Generals Object, Weapon, Armor, Locomotor, and CommandSet blocks
//! conforming to the Westwood / EA SAGE INI grammar.

use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct IniBlock {
    pub block_type: String, // e.g. "Object", "Weapon", "Armor"
    pub name: String,       // e.g. "AmericaTankCrusader", "ChinaTankOverlord"
    pub properties: HashMap<String, String>,
    pub sub_blocks: Vec<IniBlock>,
}

impl IniBlock {
    pub fn new(block_type: &str, name: &str) -> Self {
        Self {
            block_type: block_type.to_string(),
            name: name.to_string(),
            properties: HashMap::new(),
            sub_blocks: Vec::new(),
        }
    }

    pub fn get_str(&self, key: &str) -> Option<&str> {
        self.properties.get(key).map(|s| s.as_str())
    }

    pub fn get_f32(&self, key: &str) -> Option<f32> {
        self.properties.get(key)?.parse::<f32>().ok()
    }

    pub fn get_u32(&self, key: &str) -> Option<u32> {
        self.properties.get(key)?.parse::<u32>().ok()
    }

    pub fn get_bool(&self, key: &str) -> Option<bool> {
        match self.properties.get(key)?.to_uppercase().as_str() {
            "YES" | "TRUE" | "1" => Some(true),
            "NO" | "FALSE" | "0" => Some(false),
            _ => None,
        }
    }
}

pub struct SageIniParser;

impl SageIniParser {
    /// Parse a SAGE INI text stream into a list of top-level IniBlocks
    pub fn parse(content: &str) -> Vec<IniBlock> {
        let mut root_blocks = Vec::new();
        let mut block_stack: Vec<IniBlock> = Vec::new();

        for raw_line in content.lines() {
            // Strip comments (';' or '//')
            let mut line = raw_line;
            if let Some(pos) = line.find(';') {
                line = &line[..pos];
            }
            if let Some(pos) = line.find("//") {
                line = &line[..pos];
            }
            line = line.trim();

            if line.is_empty() {
                continue;
            }

            let tokens: Vec<&str> = line.split_whitespace().collect();
            if tokens.is_empty() {
                continue;
            }

            let first = tokens[0];

            if first.eq_ignore_ascii_case("End") {
                if let Some(completed_block) = block_stack.pop() {
                    if let Some(parent) = block_stack.last_mut() {
                        parent.sub_blocks.push(completed_block);
                    } else {
                        root_blocks.push(completed_block);
                    }
                }
            } else if tokens.len() >= 2 && Self::is_block_start(first) {
                // e.g. "Object AmericaTankCrusader" or "Weapon CrusaderTankGun"
                let name = tokens[1..].join(" ");
                let new_block = IniBlock::new(first, &name);
                block_stack.push(new_block);
            } else if !block_stack.is_empty() {
                // Key = Value inside a block
                if let Some(eq_pos) = line.find('=') {
                    let key = line[..eq_pos].trim().to_string();
                    let val = line[eq_pos + 1..].trim().to_string();
                    if let Some(curr) = block_stack.last_mut() {
                        curr.properties.insert(key, val);
                    }
                } else if tokens.len() >= 2 {
                    // Space separated key value
                    let key = tokens[0].to_string();
                    let val = tokens[1..].join(" ");
                    if let Some(curr) = block_stack.last_mut() {
                        curr.properties.insert(key, val);
                    }
                }
            }
        }

        // Flush any unclosed top-level blocks
        while let Some(blk) = block_stack.pop() {
            root_blocks.push(blk);
        }

        root_blocks
    }

    fn is_block_start(token: &str) -> bool {
        matches!(
            token.to_uppercase().as_str(),
            "OBJECT"
                | "WEAPON"
                | "ARMOR"
                | "LOCOMOTOR"
                | "COMMANDSET"
                | "COMMANDBUTTON"
                | "BODY"
                | "BEHAVIOR"
                | "DRAW"
                | "SPECIALPOWER"
                | "UPGRADE"
                | "AIDATA"
        )
    }
}
