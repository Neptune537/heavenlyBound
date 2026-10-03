// src/cnc/mod.rs
//! Command & Conquer Generals / Zero Hour (SAGE Engine) Subsystem
//!
//! Provides native .BIG archive streaming, SAGE INI grammar parsing,
//! USA/China/GLA faction rosters, and bridge integration into Fluoridian's SIMD ECS.

pub mod big_archive;
pub mod factions;
pub mod ini_parser;
pub mod sage_bridge;

pub mod types;

pub use big_archive::{BigArchive, BigEntry};
pub use factions::{GeneralsFaction, GeneralsRoster, GeneralsUnitSpec, UnitCategory};
pub use ini_parser::{IniBlock, SageIniParser};
pub use sage_bridge::{ActiveGeneralsEntity, SageBridge};
pub use types::{BuildTarget, Offset, UnitId};

