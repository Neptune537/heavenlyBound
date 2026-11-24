//! Seven Daughters Celestial Oracle personas, elemental matrix, and d20 breach synergy.
//!
//! Pure-Rust (`wasm32-unknown-unknown` friendly) port of `dist/celestial-oracle.js`.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct OraclePersonaSpec {
    pub id: &'static str,
    pub title: &'static str,
    pub freq_hz: Option<u32>,
    pub freq_label: &'static str,
    pub window_utc: &'static str,
    pub style: &'static str,
}

pub const ORACLE_PERSONAS: [OraclePersonaSpec; 8] = [
    OraclePersonaSpec { id: "julian", title: "Julian \"Jules\" Vance", freq_hz: None, freq_label: "Bandleader", window_utc: "All Hours", style: "Celestial-Punk VR FPS & tactical card specialist leading navigation through the Severed Grid." },
    OraclePersonaSpec { id: "maia", title: "Maia", freq_hz: Some(432), freq_label: "432 Hz", window_utc: "04:00-08:00 UTC", style: "Dawn Oceanic Ambient / Horizon Seer of the Seven Daughters." },
    OraclePersonaSpec { id: "alcyone", title: "Alcyone", freq_hz: Some(528), freq_label: "528 Hz", window_utc: "08:00-12:00 UTC", style: "High-Speed Cyberpunk D&B / Tactical Vanguard of the Seven Daughters." },
    OraclePersonaSpec { id: "asterope", title: "Asterope", freq_hz: Some(639), freq_label: "639 Hz", window_utc: "12:00-16:00 UTC", style: "Tactical Deep House & Frontline Intelligence Officer." },
    OraclePersonaSpec { id: "celaeno", title: "Celaeno", freq_hz: Some(741), freq_label: "741 Hz", window_utc: "16:00-20:00 UTC", style: "Glitch / Industrial Bass Storm Chaser." },
    OraclePersonaSpec { id: "electra", title: "Electra", freq_hz: Some(852), freq_label: "852 Hz", window_utc: "20:00-00:00 UTC", style: "Vocal Trance / Club Atlantis Envoy." },
    OraclePersonaSpec { id: "taygete", title: "Taygete", freq_hz: Some(963), freq_label: "963 Hz", window_utc: "00:00-02:00 UTC", style: "Darkwave / Abyssal Archivist." },
    OraclePersonaSpec { id: "merope", title: "Merope", freq_hz: Some(396), freq_label: "396 Hz", window_utc: "02:00-04:00 UTC", style: "Lo-Fi / Starlight Harbor Acoustic Oracle." },
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ElementSpec {
    pub element: &'static str,
    pub tint: &'static str,
    pub impact_val: u32,
    pub verb: &'static str,
    pub default_name: &'static str,
    pub tier: &'static str,
}

pub const ELEMENT_SPECS: [ElementSpec; 5] = [
    ElementSpec { element: "Fire", tint: "#ff5500", impact_val: 45, verb: "BURST", default_name: "Solar Flare Burst", tier: "RANK IV" },
    ElementSpec { element: "Water", tint: "#00b4d8", impact_val: 60, verb: "REGEN", default_name: "Aether Tidal Wave", tier: "RANK III" },
    ElementSpec { element: "Earth", tint: "#10b981", impact_val: 80, verb: "ARMOR", default_name: "Titan Bedrock Aegis", tier: "RANK V" },
    ElementSpec { element: "Air", tint: "#a855f7", impact_val: 55, verb: "EVASION", default_name: "Quantum Vortex Gale", tier: "RANK IV" },
    ElementSpec { element: "Aether", tint: "#facc15", impact_val: 100, verb: "TRANSCEND", default_name: "Celestial Miracle Halo", tier: "RANK VI" },
];

pub fn is_private_lan_host(host: &str) -> bool {
    let h = host.trim().to_ascii_lowercase();
    if h == "localhost" || h == "127.0.0.1" || h == "[::1]" || h.ends_with(".local") {
        return true;
    }
    let parts: Vec<u8> = h.split('.').filter_map(|p| p.parse::<u8>().ok()).collect();
    if parts.len() == 4 {
        return parts[0] == 10
            || (parts[0] == 192 && parts[1] == 168)
            || (parts[0] == 172 && (16..=31).contains(&parts[1]));
    }
    false
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct BreachSynergyOutcome {
    pub roll: u8,
    pub element: &'static str,
    pub crit: bool,
    pub damage_bonus_pct: u32,
    pub shards_awarded: u32,
}

pub fn evaluate_d20_breach_synergy(roll: u8, element: &str) -> BreachSynergyOutcome {
    let clamped = roll.clamp(1, 20);
    let spec = ELEMENT_SPECS
        .iter()
        .find(|s| s.element.eq_ignore_ascii_case(element))
        .unwrap_or(&ELEMENT_SPECS[0]);
    let crit = clamped >= 17;
    let bonus = u32::from(clamped) * 2 + if crit { 15 } else { 0 };
    let shards = if clamped >= 12 { spec.impact_val / 2 } else { 10 };
    BreachSynergyOutcome {
        roll: clamped,
        element: spec.element,
        crit,
        damage_bonus_pct: bonus,
        shards_awarded: shards,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn oracle_personas_lan_guard_and_d20_synergy() {
        assert_eq!(ORACLE_PERSONAS.len(), 8);
        assert_eq!(ELEMENT_SPECS.len(), 5);
        assert!(is_private_lan_host("127.0.0.1"));
        assert!(is_private_lan_host("10.0.0.58"));
        assert!(is_private_lan_host("triton.local"));
        assert!(!is_private_lan_host("play.tr7n7t7.com"));

        let crit = evaluate_d20_breach_synergy(19, "Fire");
        assert!(crit.crit);
        assert_eq!(crit.damage_bonus_pct, 53);
        assert_eq!(crit.shards_awarded, 22);
    }
}
