// src/cnc/sage_bridge.rs
//! SAGE Engine to Fluoridian Core Bridge
//!
//! Spawns and manages C&C Generals units, weapon trajectories, and base structures
//! inside Fluoridian's SIMD ECS (`SimdTransformChunk`) and physics subsystems.

use crate::camera::Camera3D;
use crate::cnc::factions::{GeneralsFaction, GeneralsUnitSpec};
use crate::ecs::SimdTransformChunk;
use crate::math::WorldPosition64;

#[derive(Debug, Clone)]
pub struct ActiveGeneralsEntity {
    pub id: u32,
    pub spec_name: String,
    pub faction: GeneralsFaction,
    pub world_pos: WorldPosition64,
    pub health: f32,
    pub max_health: f32,
    pub target_id: Option<u32>,
    pub weapon_cooldown_secs: f32,
    pub is_selected: bool,
    pub is_player_controlled: bool,
}

pub struct SageBridge {
    pub entities: Vec<ActiveGeneralsEntity>,
    pub ecs_chunk: SimdTransformChunk,
    pub next_entity_id: u32,
    pub primary_selected_id: Option<u32>,
    pub current_rts_camera: Camera3D,
    pub first_person_camera: Camera3D,
}

impl Default for SageBridge {
    fn default() -> Self {
        Self::new()
    }
}

impl SageBridge {
    pub fn new() -> Self {
        Self {
            entities: Vec::new(),
            ecs_chunk: SimdTransformChunk::new(),
            next_entity_id: 100,
            primary_selected_id: None,
            current_rts_camera: Camera3D {
                position: glam::Vec3::new(100.0, 150.0, 100.0),
                yaw: -std::f32::consts::FRAC_PI_4,
                pitch: -std::f32::consts::FRAC_PI_4,
                fov_y: 45.0_f32.to_radians(),
                aspect: 16.0 / 9.0,
                z_near: 0.1,
            },
            first_person_camera: Camera3D {
                position: glam::Vec3::new(0.0, 2.5, 0.0),
                yaw: 0.0,
                pitch: 0.0,
                fov_y: 60.0_f32.to_radians(),
                aspect: 16.0 / 9.0,
                z_near: 0.1,
            },
        }
    }

    /// Spawns a C&C Generals unit into the Fluoridian engine
    pub fn spawn_unit(
        &mut self,
        spec: &GeneralsUnitSpec,
        pos: WorldPosition64,
        is_player_controlled: bool,
    ) -> u32 {
        let id = self.next_entity_id;
        self.next_entity_id += 1;

        let entity = ActiveGeneralsEntity {
            id,
            spec_name: spec.name.to_string(),
            faction: spec.faction,
            world_pos: pos,
            health: spec.max_health,
            max_health: spec.max_health,
            target_id: None,
            weapon_cooldown_secs: 0.0,
            is_selected: false,
            is_player_controlled,
        };

        // Allocate slot in SIMD ECS
        let slot = (self.entities.len() % 1024) as usize;
        self.ecs_chunk.pos_x[slot] = pos.x as f32;
        self.ecs_chunk.pos_y[slot] = pos.y as f32;
        self.ecs_chunk.pos_z[slot] = pos.z as f32;
        self.ecs_chunk.entity_count = (self.ecs_chunk.entity_count + 1).min(1024);

        self.entities.push(entity);
        id
    }

    /// Selects an entity by ID
    pub fn select_entity(&mut self, id: u32) {
        self.primary_selected_id = Some(id);
        for e in &mut self.entities {
            e.is_selected = e.id == id;
        }
    }

    /// Updates first-person camera to align with selected unit's cockpit / cupola
    pub fn update_cockpit_camera(&mut self) {
        if let Some(id) = self.primary_selected_id {
            if let Some(e) = self.entities.iter().find(|ent| ent.id == id) {
                self.first_person_camera.position = glam::Vec3::new(
                    e.world_pos.x as f32,
                    (e.world_pos.y + 2.8) as f32,
                    e.world_pos.z as f32,
                );
            }
        }
    }

    /// Tick simulation step (movement, weapon firing, health checks)
    pub fn tick(&mut self, dt: f32) {
        for entity in &mut self.entities {
            if entity.weapon_cooldown_secs > 0.0 {
                entity.weapon_cooldown_secs = (entity.weapon_cooldown_secs - dt).max(0.0);
            }
        }
    }
}
