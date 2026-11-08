//! # Super Sentai Chassis Matrix & Elemental Synthesis (`sentai_chassis`)
//!
//! Authoritative pure-Rust implementation of the **Super Sentai 6-Slot Chassis Matrix**,
//! **Elemental Gem Hybrid Synthesis**, **Panic Swap Penalties**, and **Mana Sacrifice Yield Formulas**
//! specified in Section 5 of `SERAPHIM_UNBOUND_MASTER_DOSSIER.md`.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Elemental Attunement types for socket gems and faction affinity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AttunementElement {
    Fire,  // Ignis
    Bio,   // Toxin / Acid
    Hydro, // Aqua / Water
    Volt,  // Electro / Lightning
    Terra, // Geo / Earth
    Aero,  // Zephyr / Wind
}

impl AttunementElement {
    pub fn display_name(&self) -> &'static str {
        match self {
            Self::Fire => "Fire (Ignis)",
            Self::Bio => "Bio (Toxin)",
            Self::Hydro => "Hydro (Aqua)",
            Self::Volt => "Volt (Electro)",
            Self::Terra => "Terra (Geo)",
            Self::Aero => "Aero (Zephyr)",
        }
    }
}

/// Hybrid Synthesis reaction resulting from combining two gems in Sockets [5] and [6].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum HybridSynthesisReaction {
    /// Fire + Bio: Attacks melt armor by 40% and leave lingering radioactive acid pools.
    CorrosivePlasma,
    /// Hydro + Volt: Kinetic shots cause lightning to chain up to 4 nearby targets.
    ArcCurrent,
    /// Fire + Volt: Micro-explosions on consecutive hits; stuns enemy mechs for 1.5s.
    ThermalOverload,
    /// Terra + Hydro: High-friction ground sludge reducing enemy vehicle speed by 60% for 5s.
    PermafrostMud,
    /// Bio + Volt: Drains 20 kW of grid power from target structures/mechs per sec, shutting down radars.
    NeuroEmp,
    /// Terra + Fire: Deploys permanent defensive lava barriers deflecting 50% of incoming shells.
    VolcanicSlag,
    /// Dual resonant gems or unlisted combination: Standard elemental resonance.
    ResonantOverdrive,
}

impl HybridSynthesisReaction {
    /// Evaluates the pair of Attunement Gems in an order-independent fashion.
    pub fn evaluate(gem_a: AttunementElement, gem_b: AttunementElement) -> Self {
        use AttunementElement::*;
        match (gem_a, gem_b) {
            (Fire, Bio) | (Bio, Fire) => Self::CorrosivePlasma,
            (Hydro, Volt) | (Volt, Hydro) => Self::ArcCurrent,
            (Fire, Volt) | (Volt, Fire) => Self::ThermalOverload,
            (Terra, Hydro) | (Hydro, Terra) => Self::PermafrostMud,
            (Bio, Volt) | (Volt, Bio) => Self::NeuroEmp,
            (Terra, Fire) | (Fire, Terra) => Self::VolcanicSlag,
            _ => Self::ResonantOverdrive,
        }
    }

    pub fn display_name(&self) -> &'static str {
        match self {
            Self::CorrosivePlasma => "Corrosive Plasma Mist",
            Self::ArcCurrent => "Arc Current Chain",
            Self::ThermalOverload => "Thermal Overload Blast",
            Self::PermafrostMud => "Permafrost Mud Sludge",
            Self::NeuroEmp => "Neuro-EMP Grid Siphon",
            Self::VolcanicSlag => "Volcanic Slag Barrier",
            Self::ResonantOverdrive => "Resonant Elemental Overdrive",
        }
    }
}

/// Item equipped in the non-gem slots (Catalyst, Aegis, Core, Relic).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChassisEquipmentItem {
    pub id: Uuid,
    pub name: String,
    pub tier: u32,
    pub mass_kg: f32,
    pub element_affinity: Option<AttunementElement>,
    pub current_hp: f32,
    pub max_hp: f32,
}

impl ChassisEquipmentItem {
    pub fn new(name: impl Into<String>, tier: u32, mass_kg: f32, element: Option<AttunementElement>) -> Self {
        Self {
            id: Uuid::new_v4(),
            name: name.into(),
            tier: tier.clamp(1, 5),
            mass_kg,
            element_affinity: element,
            current_hp: 100.0,
            max_hp: 100.0,
        }
    }

    /// Computes the raw Mana energy yield if this equipment or card is sacrificed:
    /// E_yield = Tier * 100 * (1 + AffinityBonus) * (CurrentHP / MaxHP)^0.5
    pub fn calculate_sacrifice_energy(&self, active_attunements: &[AttunementElement]) -> f32 {
        let base_energy = (self.tier.clamp(1, 5) as f32) * 100.0;
        let affinity_bonus = if let Some(affinity) = self.element_affinity {
            if active_attunements.contains(&affinity) {
                0.25
            } else {
                0.0
            }
        } else {
            0.0
        };

        let hp_ratio = (self.current_hp / self.max_hp.max(1.0)).clamp(0.0, 1.0);
        let durability_factor = hp_ratio.sqrt();

        base_energy * (1.0 + affinity_bonus) * durability_factor
    }
}

/// Super Sentai Chassis Awakening Stage driven by accumulated Mana pool.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum ChassisAwakeningStage {
    /// Normal operation (<250 Mana).
    Dormant = 0,
    /// >= 250 Mana: Passive shield regeneration (+25 HP/s).
    Stage1Awaken = 1,
    /// >= 500 Mana: Secondary weapon burst fire and 30% mobility cooldown reduction.
    Stage2Surge = 2,
    /// >= 1,000 Mana: 15s Karman vortex flight and Orbital Ion Cannon Strike reticle unlocked.
    Stage3OrbitalSeraph = 3,
}

impl ChassisAwakeningStage {
    pub fn from_mana(mana: f32) -> Self {
        if mana >= 1000.0 {
            Self::Stage3OrbitalSeraph
        } else if mana >= 500.0 {
            Self::Stage2Surge
        } else if mana >= 250.0 {
            Self::Stage1Awaken
        } else {
            Self::Dormant
        }
    }
}

/// 6-Slot Super Sentai Chassis Matrix:
/// [1] Catalyst: Primary Offensive Lance/Weapon
/// [2] Aegis: Defensive Shield/Hardlight
/// [3] Core: Power Supply/Composite Engine
/// [4] Relic: Mobility/Thruster Booster
/// [5] Attunement Gem Alpha
/// [6] Attunement Gem Beta
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SuperSentaiChassisMatrix {
    pub catalyst: Option<ChassisEquipmentItem>,
    pub aegis: Option<ChassisEquipmentItem>,
    pub core: Option<ChassisEquipmentItem>,
    pub relic: Option<ChassisEquipmentItem>,
    pub gem_alpha: Option<AttunementElement>,
    pub gem_beta: Option<AttunementElement>,

    // Dynamic Combat & Mana State
    pub in_combat_timer_sec: f32,
    pub panic_lock_frames_remaining: u32,
    pub stamina_pct: f32,
    pub movement_speed_multiplier: f32,
    pub movement_penalty_timer_sec: f32,
    pub mana_pool: f32,
    pub current_awakening_stage: ChassisAwakeningStage,
}

impl Default for SuperSentaiChassisMatrix {
    fn default() -> Self {
        Self {
            catalyst: None,
            aegis: None,
            core: None,
            relic: None,
            gem_alpha: None,
            gem_beta: None,
            in_combat_timer_sec: 0.0,
            panic_lock_frames_remaining: 0,
            stamina_pct: 100.0,
            movement_speed_multiplier: 1.0,
            movement_penalty_timer_sec: 0.0,
            mana_pool: 0.0,
            current_awakening_stage: ChassisAwakeningStage::Dormant,
        }
    }
}

impl SuperSentaiChassisMatrix {
    pub fn new() -> Self {
        Self::default()
    }

    /// Flags the chassis as actively in combat for 6.0 seconds.
    pub fn tag_in_combat(&mut self) {
        self.in_combat_timer_sec = 6.0;
    }

    pub fn is_in_combat(&self) -> bool {
        self.in_combat_timer_sec > 0.0
    }

    /// Evaluates current active attunements in sockets [5] and [6].
    pub fn active_attunements(&self) -> Vec<AttunementElement> {
        let mut list = Vec::new();
        if let Some(a) = self.gem_alpha {
            list.push(a);
        }
        if let Some(b) = self.gem_beta {
            list.push(b);
        }
        list
    }

    /// Returns the active hybrid synthesis reaction if both gems are slotted.
    pub fn active_hybrid_synthesis(&self) -> Option<HybridSynthesisReaction> {
        match (self.gem_alpha, self.gem_beta) {
            (Some(a), Some(b)) => Some(HybridSynthesisReaction::evaluate(a, b)),
            _ => None,
        }
    }

    /// Equips or swaps an item into one of the 4 hardware slots.
    /// If performed during combat, applies the strict Panic Swapping Penalties:
    /// - 30 simulation frames (500ms) weapon lock
    /// - Immediate -15.0% maximum stamina drain
    /// - Speed reduced to 75% (-25%) for 4.5 seconds
    /// Returns the previously equipped item (if any).
    pub fn equip_slot(
        &mut self,
        slot_index: usize,
        item: ChassisEquipmentItem,
        is_outside_karman_safe_zone: bool,
    ) -> Result<Option<ChassisEquipmentItem>, &'static str> {
        if self.is_in_combat() {
            self.apply_panic_swap_penalties(is_outside_karman_safe_zone);
        }

        match slot_index {
            1 => Ok(std::mem::replace(&mut self.catalyst, Some(item))),
            2 => Ok(std::mem::replace(&mut self.aegis, Some(item))),
            3 => Ok(std::mem::replace(&mut self.core, Some(item))),
            4 => Ok(std::mem::replace(&mut self.relic, Some(item))),
            _ => Err("Invalid hardware slot index (must be 1..=4)"),
        }
    }

    /// Attunes Gem Alpha [5] or Gem Beta [6]. Applies panic penalty if during combat.
    pub fn socket_gem(
        &mut self,
        socket_slot: usize,
        gem: AttunementElement,
        is_outside_karman_safe_zone: bool,
    ) -> Result<(), &'static str> {
        if self.is_in_combat() {
            self.apply_panic_swap_penalties(is_outside_karman_safe_zone);
        }

        match socket_slot {
            5 => {
                self.gem_alpha = Some(gem);
                Ok(())
            }
            6 => {
                self.gem_beta = Some(gem);
                Ok(())
            }
            _ => Err("Invalid gem socket index (must be 5 or 6)"),
        }
    }

    /// Internal helper applying the 4 panic swap penalty effects.
    fn apply_panic_swap_penalties(&mut self, is_outside_karman_safe_zone: bool) {
        // 1. Cooldown Penalty: 30 simulation frames (500ms @ 60Hz)
        self.panic_lock_frames_remaining = self.panic_lock_frames_remaining.max(30);

        // 2. Stamina Drain: -15.0% maximum stamina
        self.stamina_pct = (self.stamina_pct - 15.0).max(0.0);

        // 3. Movement Inertia Spike: -25.0% speed for 4.5s
        self.movement_speed_multiplier = 0.75;
        self.movement_penalty_timer_sec = 4.5;

        // 4. Karman Storm Vulnerability multiplier note: caller applies 1.5x atmospheric burn
        let _ = is_outside_karman_safe_zone;
    }

    /// Sacrifices an item into the Chassis Mana Pool and recalculates Awakening stage.
    pub fn sacrifice_item(&mut self, item: &ChassisEquipmentItem) -> f32 {
        let active = self.active_attunements();
        let energy = item.calculate_sacrifice_energy(&active);
        self.mana_pool += energy;
        self.current_awakening_stage = ChassisAwakeningStage::from_mana(self.mana_pool);
        energy
    }

    /// Advances simulation frame (60Hz deterministic tick).
    pub fn update_frame(&mut self, dt_seconds: f32) {
        if self.in_combat_timer_sec > 0.0 {
            self.in_combat_timer_sec = (self.in_combat_timer_sec - dt_seconds).max(0.0);
        }

        if self.panic_lock_frames_remaining > 0 {
            self.panic_lock_frames_remaining -= 1;
        }

        if self.movement_penalty_timer_sec > 0.0 {
            self.movement_penalty_timer_sec = (self.movement_penalty_timer_sec - dt_seconds).max(0.0);
            if self.movement_penalty_timer_sec == 0.0 {
                self.movement_speed_multiplier = 1.0;
            }
        }

        // Natural stamina recovery if not locked
        if self.panic_lock_frames_remaining == 0 && self.stamina_pct < 100.0 {
            self.stamina_pct = (self.stamina_pct + 10.0 * dt_seconds).min(100.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hybrid_elemental_synthesis_reactions() {
        assert_eq!(
            HybridSynthesisReaction::evaluate(AttunementElement::Fire, AttunementElement::Bio),
            HybridSynthesisReaction::CorrosivePlasma
        );
        assert_eq!(
            HybridSynthesisReaction::evaluate(AttunementElement::Bio, AttunementElement::Fire),
            HybridSynthesisReaction::CorrosivePlasma
        );
        assert_eq!(
            HybridSynthesisReaction::evaluate(AttunementElement::Hydro, AttunementElement::Volt),
            HybridSynthesisReaction::ArcCurrent
        );
        assert_eq!(
            HybridSynthesisReaction::evaluate(AttunementElement::Fire, AttunementElement::Volt),
            HybridSynthesisReaction::ThermalOverload
        );
        assert_eq!(
            HybridSynthesisReaction::evaluate(AttunementElement::Terra, AttunementElement::Hydro),
            HybridSynthesisReaction::PermafrostMud
        );
        assert_eq!(
            HybridSynthesisReaction::evaluate(AttunementElement::Bio, AttunementElement::Volt),
            HybridSynthesisReaction::NeuroEmp
        );
        assert_eq!(
            HybridSynthesisReaction::evaluate(AttunementElement::Terra, AttunementElement::Fire),
            HybridSynthesisReaction::VolcanicSlag
        );
    }

    #[test]
    fn test_sacrifice_energy_formula_and_affinity() {
        let lance = ChassisEquipmentItem::new("Heavy Lance", 3, 45.0, Some(AttunementElement::Fire));

        // No affinity: Tier 3 * 100 * (1 + 0.0) * (1.0)^0.5 = 300.0
        let yield_no_affinity = lance.calculate_sacrifice_energy(&[AttunementElement::Hydro]);
        assert_eq!(yield_no_affinity, 300.0);

        // With Fire affinity: Tier 3 * 100 * (1 + 0.25) * (1.0)^0.5 = 375.0
        let yield_affinity = lance.calculate_sacrifice_energy(&[AttunementElement::Fire]);
        assert_eq!(yield_affinity, 375.0);
    }

    #[test]
    fn test_mana_accumulation_and_awakening_stages() {
        let mut matrix = SuperSentaiChassisMatrix::new();
        assert_eq!(matrix.current_awakening_stage, ChassisAwakeningStage::Dormant);

        // Sacrifice Tier 2 item (200 Mana)
        let item1 = ChassisEquipmentItem::new("Hardlight Shield", 2, 20.0, None);
        matrix.sacrifice_item(&item1);
        assert_eq!(matrix.current_awakening_stage, ChassisAwakeningStage::Dormant);

        // Sacrifice Tier 1 item (100 Mana -> Total 300 Mana => Stage 1 Awaken >= 250)
        let item2 = ChassisEquipmentItem::new("Composite Core", 1, 10.0, None);
        matrix.sacrifice_item(&item2);
        assert_eq!(matrix.current_awakening_stage, ChassisAwakeningStage::Stage1Awaken);

        // Sacrifice Tier 3 item (300 Mana -> Total 600 Mana => Stage 2 Surge >= 500)
        let item3 = ChassisEquipmentItem::new("Thruster Booster", 3, 15.0, None);
        matrix.sacrifice_item(&item3);
        assert_eq!(matrix.current_awakening_stage, ChassisAwakeningStage::Stage2Surge);

        // Sacrifice Tier 4 item (400 Mana -> Total 1000 Mana => Stage 3 Orbital Seraph >= 1000)
        let item4 = ChassisEquipmentItem::new("Orbital Relic", 4, 30.0, None);
        matrix.sacrifice_item(&item4);
        assert_eq!(matrix.current_awakening_stage, ChassisAwakeningStage::Stage3OrbitalSeraph);
    }

    #[test]
    fn test_panic_swapping_penalties_under_combat() {
        let mut matrix = SuperSentaiChassisMatrix::new();
        matrix.tag_in_combat();
        assert!(matrix.is_in_combat());

        let lance = ChassisEquipmentItem::new("Heavy Lance", 3, 45.0, Some(AttunementElement::Fire));
        let _ = matrix.equip_slot(1, lance, false);

        // Verify penalties applied
        assert_eq!(matrix.panic_lock_frames_remaining, 30);
        assert_eq!(matrix.stamina_pct, 85.0); // 100 - 15%
        assert_eq!(matrix.movement_speed_multiplier, 0.75); // -25%
        assert_eq!(matrix.movement_penalty_timer_sec, 4.5);

        // Step simulation 30 frames
        for _ in 0..30 {
            matrix.update_frame(1.0 / 60.0);
        }
        assert_eq!(matrix.panic_lock_frames_remaining, 0);
        assert!(matrix.movement_penalty_timer_sec > 0.0); // 4.5 - 0.5s = 4.0s remaining
    }
}
