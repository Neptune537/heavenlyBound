// src/lighting/ik.rs
//! Analytical Two-Bone IK and Iterative FABRIK Solvers.

use glam::Vec3;

pub struct TwoBoneIkSolver;

impl TwoBoneIkSolver {
    /// Solves analytical 2-bone IK (e.g. upper arm + forearm, or thigh + calf)
    /// Returns joint elbow/knee position
    pub fn solve(root: Vec3, target: Vec3, length_a: f32, length_b: f32, bend_hint: Vec3) -> Vec3 {
        let to_target = target - root;
        let dist = to_target.length().clamp(0.001, length_a + length_b - 0.001);

        // Law of cosines: c^2 = a^2 + b^2 - 2ab*cos(angle)
        let cos_angle_a = (length_a * length_a + dist * dist - length_b * length_b) / (2.0 * length_a * dist);
        let angle_a = cos_angle_a.clamp(-1.0, 1.0).acos();

        let dir_target = to_target.normalize();
        let normal = (bend_hint - root).cross(dir_target).normalize();
        let bend_dir = dir_target.cross(normal).normalize();

        root + (dir_target * angle_a.cos() + bend_dir * angle_a.sin()) * length_a
    }
}

pub struct FabrikChain {
    pub points: Vec<Vec3>,
    pub lengths: Vec<f32>,
}

impl FabrikChain {
    pub fn new(points: Vec<Vec3>) -> Self {
        let lengths = points.windows(2).map(|w| (w[1] - w[0]).length()).collect();
        Self { points, lengths }
    }

    /// Solves Forward And Backward Reaching Inverse Kinematics (FABRIK)
    pub fn solve(&mut self, target: Vec3, iterations: usize) {
        let n = self.points.len();
        if n < 2 {
            return;
        }
        let root = self.points[0];

        for _ in 0..iterations {
            // Backward pass (end-effector to root)
            self.points[n - 1] = target;
            for i in (0..n - 1).rev() {
                let dir = (self.points[i] - self.points[i + 1]).normalize();
                self.points[i] = self.points[i + 1] + dir * self.lengths[i];
            }

            // Forward pass (root to end-effector)
            self.points[0] = root;
            for i in 0..n - 1 {
                let dir = (self.points[i + 1] - self.points[i]).normalize();
                self.points[i + 1] = self.points[i] + dir * self.lengths[i];
            }
        }
    }
}
