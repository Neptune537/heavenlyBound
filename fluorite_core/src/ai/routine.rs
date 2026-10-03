// src/ai/routine.rs
//! 24-Hour Diurnal NPC Schedules & Routine State Machines.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiurnalActivity {
    Sleeping,
    Commuting,
    Working,
    Socializing,
    Recreation,
}

pub struct NpcDailySchedule {
    pub home_pos: [f32; 3],
    pub work_pos: [f32; 3],
    pub social_pos: [f32; 3],
}

impl Default for NpcDailySchedule {
    fn default() -> Self {
        Self {
            home_pos: [0.0, 0.0, 0.0],
            work_pos: [200.0, 0.0, 150.0],
            social_pos: [50.0, 0.0, -80.0],
        }
    }
}

impl NpcDailySchedule {
    /// Determines active activity based on 24-hour normalized time (0.0..1.0 where 0.0 = midnight):
    /// 0.00..0.25 (00:00 - 06:00): Sleep
    /// 0.25..0.33 (06:00 - 08:00): Commute
    /// 0.33..0.70 (08:00 - 17:00): Work
    /// 0.70..0.90 (17:00 - 21:30): Socialize / Recreation
    /// 0.90..1.00 (21:30 - 24:00): Sleep
    pub fn get_activity_for_time(&self, normalized_time: f32) -> (DiurnalActivity, [f32; 3]) {
        let t = normalized_time % 1.0;
        if t < 0.25 || t >= 0.90 {
            (DiurnalActivity::Sleeping, self.home_pos)
        } else if t < 0.33 {
            (DiurnalActivity::Commuting, self.work_pos)
        } else if t < 0.70 {
            (DiurnalActivity::Working, self.work_pos)
        } else {
            (DiurnalActivity::Socializing, self.social_pos)
        }
    }
}
