//! Avatar distance LOD selection, per-foot terrain IK, and 4-Club elemental martial combat.
//!
//! Pure-Rust (`wasm32-unknown-unknown` friendly) simulation core matching `dist/index.html`.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u32)]
pub enum AvatarLodTier {
    Lod0 = 0,
    Lod1 = 1,
    Lod2 = 2,
}

/// Selects avatar mesh detail tier from camera distance in meters (`< 28m -> Lod0`, `<= 75m -> Lod1`, `> 75m -> Lod2`).
pub fn select_avatar_lod_tier(camera_distance_m: f32) -> AvatarLodTier {
    if !camera_distance_m.is_finite() || camera_distance_m < 28.0 {
        AvatarLodTier::Lod0
    } else if camera_distance_m <= 75.0 {
        AvatarLodTier::Lod1
    } else {
        AvatarLodTier::Lod2
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct AvatarFootIk {
    pub left_foot_y: f64,
    pub right_foot_y: f64,
    pub foot_clearance: f64,
    pub hip_offset: f64,
    pub pitch: f64,
    pub roll: f64,
}

/// Computes per-foot sloped terrain IK clearance, hip lift, pitch, and roll (`0` slope inside dungeons).
pub fn compute_avatar_foot_ik(
    x: f64,
    z: f64,
    yaw: f64,
    speed_mps: f64,
    time_ms: f64,
    in_dungeon: bool,
    terrain_height: impl Fn(f64, f64) -> f64,
) -> AvatarFootIk {
    let center = terrain_height(x, z);
    if in_dungeon {
        return AvatarFootIk {
            left_foot_y: center,
            right_foot_y: center,
            foot_clearance: center,
            hip_offset: 0.0,
            pitch: 0.0,
            roll: 0.0,
        };
    }
    let forward_x = yaw.sin();
    let forward_z = yaw.cos();
    let right_x = forward_z;
    let right_z = -forward_x;
    let stride_phase = if speed_mps > 0.25 {
        (time_ms * 0.008).sin() * 0.26
    } else {
        0.0
    };
    let left_foot_y = terrain_height(
        x - right_x * 0.19 + forward_x * stride_phase,
        z - right_z * 0.19 + forward_z * stride_phase,
    );
    let right_foot_y = terrain_height(
        x + right_x * 0.19 - forward_x * stride_phase,
        z + right_z * 0.19 - forward_z * stride_phase,
    );
    let span = 0.38;
    let front = terrain_height(x + forward_x * span, z + forward_z * span);
    let back = terrain_height(x - forward_x * span, z - forward_z * span);
    let pitch = (-(front - back).atan2(span * 2.0)).clamp(-0.16, 0.16);
    let roll = ((right_foot_y - left_foot_y).atan2(span)).clamp(-0.16, 0.16);
    let foot_clearance = center.max(left_foot_y.min(right_foot_y) + (left_foot_y - right_foot_y).abs() * 0.5);
    let hip_offset = (foot_clearance - center).max(0.0);
    AvatarFootIk {
        left_foot_y,
        right_foot_y,
        foot_clearance,
        hip_offset,
        pitch,
        roll,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ElementalDiscipline {
    Water,
    Fire,
    Earth,
    Air,
    /// 852 Hz Kinetic Arc Vanguard (Electra)
    PlasmaArc,
    /// 741 Hz Electromagnetic Storm Disruptor (Celaeno)
    GlitchStorm,
    /// 528 Hz Temporal Velocity Dash (Alcyone)
    TemporalDash,
}

impl ElementalDiscipline {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Water => "water",
            Self::Fire => "fire",
            Self::Earth => "earth",
            Self::Air => "air",
            Self::PlasmaArc => "plasma_arc",
            Self::GlitchStorm => "glitch_storm",
            Self::TemporalDash => "temporal_dash",
        }
    }

    pub fn technique_spec(self) -> ElementalTechniqueSpec {
        match self {
            Self::Water => ElementalTechniqueSpec {
                skill: CombatSkill::Counter,
                label: "Flowing Redirection Counter",
                windup_ms: 120,
                active_ms: 260,
                recovery_ms: 220,
                stamina_cost: 14.0,
                cooldown_ms: 450.0,
                counter_window_ms: 320,
                requires_grounded: false,
            },
            Self::Fire => ElementalTechniqueSpec {
                skill: CombatSkill::Strike,
                label: "Committed Heat Strike Lane",
                windup_ms: 90,
                active_ms: 240,
                recovery_ms: 280,
                stamina_cost: 18.0,
                cooldown_ms: 500.0,
                counter_window_ms: 180,
                requires_grounded: false,
            },
            Self::Earth => ElementalTechniqueSpec {
                skill: CombatSkill::Burst,
                label: "Planted Ground Shock",
                windup_ms: 180,
                active_ms: 300,
                recovery_ms: 320,
                stamina_cost: 22.0,
                cooldown_ms: 700.0,
                counter_window_ms: 240,
                requires_grounded: true,
            },
            Self::Air => ElementalTechniqueSpec {
                skill: CombatSkill::Guard,
                label: "Lateral Pressure Sweep",
                windup_ms: 80,
                active_ms: 240,
                recovery_ms: 180,
                stamina_cost: 12.0,
                cooldown_ms: 380.0,
                counter_window_ms: 280,
                requires_grounded: false,
            },
            // FIX: Tightened arc spread & reduced stamina consumption for 852Hz Electra Vanguard
            Self::PlasmaArc => ElementalTechniqueSpec {
                skill: CombatSkill::Strike,
                label: "Focused 852Hz Kinetic Plasma Arc",
                windup_ms: 60,
                active_ms: 180,
                recovery_ms: 140,
                stamina_cost: 11.0,
                cooldown_ms: 320.0,
                counter_window_ms: 160,
                requires_grounded: false,
            },
            // FIX: Diminishing returns & regulated interrupt cost for 741Hz Celaeno Glitch
            Self::GlitchStorm => ElementalTechniqueSpec {
                skill: CombatSkill::Burst,
                label: "Calibrated 741Hz Glitch Storm Pulse",
                windup_ms: 110,
                active_ms: 220,
                recovery_ms: 240,
                stamina_cost: 16.0,
                cooldown_ms: 550.0,
                counter_window_ms: 200,
                requires_grounded: false,
            },
            // FIX: Swept-sphere high-velocity tracking & reduced cancel lag for 528Hz Alcyone
            Self::TemporalDash => ElementalTechniqueSpec {
                skill: CombatSkill::Stance,
                label: "528Hz Temporal Velocity Swept Dash",
                windup_ms: 40,
                active_ms: 160,
                recovery_ms: 100,
                stamina_cost: 9.0,
                cooldown_ms: 280.0,
                counter_window_ms: 220,
                requires_grounded: false,
            },
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CombatSkill {
    Stance,
    Strike,
    Guard,
    Counter,
    Burst,
    Seal,
}

impl CombatSkill {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Stance => "stance",
            Self::Strike => "strike",
            Self::Guard => "guard",
            Self::Counter => "counter",
            Self::Burst => "burst",
            Self::Seal => "seal",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ElementalTechniqueSpec {
    pub skill: CombatSkill,
    pub label: &'static str,
    pub windup_ms: u32,
    pub active_ms: u32,
    pub recovery_ms: u32,
    pub stamina_cost: f64,
    pub cooldown_ms: f64,
    pub counter_window_ms: u32,
    pub requires_grounded: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CombatTechniqueOutcome {
    pub discipline: ElementalDiscipline,
    pub skill: CombatSkill,
    pub remaining_stamina: f64,
}

#[derive(Debug, Clone)]
pub struct ElementalCombatState {
    pub stamina: f64,
    last_used_ms: HashMap<ElementalDiscipline, f64>,
}

impl Default for ElementalCombatState {
    fn default() -> Self {
        Self {
            stamina: 100.0,
            last_used_ms: HashMap::new(),
        }
    }
}

impl ElementalCombatState {
    pub fn regen_stamina(&mut self, dt_secs: f64) {
        if dt_secs.is_finite() && dt_secs > 0.0 {
            self.stamina = (self.stamina + dt_secs * 16.0).min(100.0);
        }
    }

    pub fn execute_technique(
        &mut self,
        discipline: ElementalDiscipline,
        skill_override: Option<CombatSkill>,
        airborne_in_dart: bool,
        now_ms: f64,
    ) -> Result<CombatTechniqueOutcome, &'static str> {
        let spec = discipline.technique_spec();
        if spec.requires_grounded && airborne_in_dart {
            return Err("Earth techniques require stable ground");
        }
        if let Some(&last) = self.last_used_ms.get(&discipline) {
            if now_ms - last < spec.cooldown_ms {
                return Err("Technique cooling down");
            }
        }
        if self.stamina < spec.stamina_cost {
            return Err("Insufficient stamina");
        }
        self.last_used_ms.insert(discipline, now_ms);
        self.stamina = (self.stamina - spec.stamina_cost).max(0.0);
        Ok(CombatTechniqueOutcome {
            discipline,
            skill: skill_override.unwrap_or(spec.skill),
            remaining_stamina: self.stamina,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn avatar_lod_tier_matches_camera_distance_thresholds() {
        assert_eq!(select_avatar_lod_tier(10.0), AvatarLodTier::Lod0);
        assert_eq!(select_avatar_lod_tier(27.99), AvatarLodTier::Lod0);
        assert_eq!(select_avatar_lod_tier(28.0), AvatarLodTier::Lod1);
        assert_eq!(select_avatar_lod_tier(75.0), AvatarLodTier::Lod1);
        assert_eq!(select_avatar_lod_tier(75.01), AvatarLodTier::Lod2);
        assert_eq!(select_avatar_lod_tier(f32::NAN), AvatarLodTier::Lod0);
    }

    #[test]
    fn foot_ik_adapts_to_sloped_terrain_and_resets_inside_dungeon() {
        let slope_ik = compute_avatar_foot_ik(10.0, 5.0, 0.0, 4.0, 1000.0, false, |px, _| {
            px * 0.25 + 1.0
        });
        assert!(slope_ik.roll.abs() > 0.01);
        assert!(slope_ik.hip_offset >= 0.0);
        let dungeon_ik = compute_avatar_foot_ik(10.0, 5.0, 0.0, 4.0, 1000.0, true, |px, _| {
            px * 0.25 + 1.0
        });
        assert_eq!(dungeon_ik.pitch, 0.0);
        assert_eq!(dungeon_ik.roll, 0.0);
        assert_eq!(dungeon_ik.hip_offset, 0.0);
    }

    #[test]
    fn four_club_combat_enforces_cooldown_stamina_and_earth_grounding() {
        let mut combat = ElementalCombatState::default();
        let water = combat
            .execute_technique(ElementalDiscipline::Water, None, false, 1000.0)
            .unwrap();
        assert_eq!(water.skill, CombatSkill::Counter);
        assert!((water.remaining_stamina - 86.0).abs() < 1e-6);

        assert_eq!(
            combat.execute_technique(ElementalDiscipline::Water, None, false, 1100.0),
            Err("Technique cooling down")
        );
        assert_eq!(
            combat.execute_technique(ElementalDiscipline::Earth, None, true, 1200.0),
            Err("Earth techniques require stable ground")
        );
        let earth = combat
            .execute_technique(ElementalDiscipline::Earth, None, false, 1300.0)
            .unwrap();
        assert_eq!(earth.skill, CombatSkill::Burst);

        combat.stamina = 5.0;
        assert_eq!(
            combat.execute_technique(ElementalDiscipline::Fire, None, false, 5000.0),
            Err("Insufficient stamina")
        );
        combat.regen_stamina(2.0);
        assert!((combat.stamina - 37.0).abs() < 1e-6);
    }
}
