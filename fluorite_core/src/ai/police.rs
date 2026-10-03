// src/ai/police.rs
//! 1-5 Star Tactical Police Dispatch System with Escalation Hierarchy.

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum WantedLevel {
    Clear = 0,
    OneStar = 1,   // Local patrol unit search
    TwoStar = 2,   // Aggressive cruiser intercept
    ThreeStar = 3, // SWAT dispatch & spiked roadblocks
    FourStar = 4,  // Heavy armored tactical vehicles & SWAT snipers
    FiveStar = 5,  // Military airborne gunships & maximum lethal force
}

#[derive(Clone, Debug)]
pub struct PoliceDispatchState {
    pub current_wanted_level: WantedLevel,
    pub last_known_player_pos: [f32; 3],
    pub search_radius_meters: f32,
    pub dispatch_cooldown_seconds: f32,
    pub active_units_count: u32,
    pub roadblocks_deployed: bool,
    pub air_support_active: bool,
}

impl Default for PoliceDispatchState {
    fn default() -> Self {
        Self {
            current_wanted_level: WantedLevel::Clear,
            last_known_player_pos: [0.0, 0.0, 0.0],
            search_radius_meters: 0.0,
            dispatch_cooldown_seconds: 0.0,
            active_units_count: 0,
            roadblocks_deployed: false,
            air_support_active: false,
        }
    }
}

impl PoliceDispatchState {
    /// Escalates or updates wanted level and dispatches appropriate assets
    pub fn set_wanted_level(&mut self, level: WantedLevel, player_pos: [f32; 3]) {
        self.current_wanted_level = level;
        self.last_known_player_pos = player_pos;

        match level {
            WantedLevel::Clear => {
                self.search_radius_meters = 0.0;
                self.active_units_count = 0;
                self.roadblocks_deployed = false;
                self.air_support_active = false;
            }
            WantedLevel::OneStar => {
                self.search_radius_meters = 150.0;
                self.active_units_count = 2;
                self.roadblocks_deployed = false;
                self.air_support_active = false;
            }
            WantedLevel::TwoStar => {
                self.search_radius_meters = 300.0;
                self.active_units_count = 5;
                self.roadblocks_deployed = false;
                self.air_support_active = false;
            }
            WantedLevel::ThreeStar => {
                self.search_radius_meters = 500.0;
                self.active_units_count = 10;
                self.roadblocks_deployed = true;
                self.air_support_active = true;
            }
            WantedLevel::FourStar => {
                self.search_radius_meters = 800.0;
                self.active_units_count = 18;
                self.roadblocks_deployed = true;
                self.air_support_active = true;
            }
            WantedLevel::FiveStar => {
                self.search_radius_meters = 1500.0;
                self.active_units_count = 32;
                self.roadblocks_deployed = true;
                self.air_support_active = true;
            }
        }
    }
}
