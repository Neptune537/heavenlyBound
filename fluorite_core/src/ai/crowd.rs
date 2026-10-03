// src/ai/crowd.rs
//! Crowd Density Flow Fields with Mutual Collision Avoidance.

use glam::Vec2;

#[derive(Clone, Debug)]
pub struct CrowdAgent {
    pub position: Vec2,
    pub velocity: Vec2,
    pub preferred_speed: f32,
    pub radius: f32,
}

pub struct CrowdFlowField {
    pub grid_width: usize,
    pub grid_height: usize,
    pub cell_size: f32,
    pub flow_directions: Vec<Vec2>,
}

impl CrowdFlowField {
    pub fn new(width: usize, height: usize, cell_size: f32, default_dir: Vec2) -> Self {
        Self {
            grid_width: width,
            grid_height: height,
            cell_size,
            flow_directions: vec![default_dir.normalize(); width * height],
        }
    }

    pub fn sample_flow(&self, pos: Vec2) -> Vec2 {
        let gx = ((pos.x / self.cell_size).floor() as usize).min(self.grid_width.saturating_sub(1));
        let gy = ((pos.y / self.cell_size).floor() as usize).min(self.grid_height.saturating_sub(1));
        self.flow_directions[gy * self.grid_width + gx]
    }

    /// Evaluates agent steering with reciprocal avoidance:
    /// Desired Velocity = Flow Direction + Separation Vector
    pub fn step_agent(&self, agent: &mut CrowdAgent, neighbors: &[CrowdAgent], dt: f32) {
        let flow_dir = self.sample_flow(agent.position);
        let mut separation = Vec2::ZERO;

        for other in neighbors {
            let diff = agent.position - other.position;
            let dist = diff.length();
            let min_dist = agent.radius + other.radius;
            if dist > 0.001 && dist < min_dist {
                separation += (diff / dist) * (min_dist - dist);
            }
        }

        let target_vel = flow_dir * agent.preferred_speed + separation * 2.0;
        agent.velocity = agent.velocity.lerp(target_vel, (dt * 5.0).min(1.0));
        agent.position += agent.velocity * dt;
    }
}
