//! # Shared Pause Menu UI Components for Lemuria (Pure Rust - Zero Flutter)
//!
//! Provides the complete state, navigation tabs, and data structures for
//! the authentic AAA in-game Pause Menu HUD across Android (Tab S7) and Desktop.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MarketplaceTab {
    TacticalMap,
    TheaterRadio,
    CinemaTheater,
    Marketplace,
    VirtualStore,
    VehicleTelemetry,
    CharacterStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarketplaceItem {
    pub id: String,
    pub title: String,
    pub description: String,
    pub price_amount: f64,
    pub price_currency: String,
    pub is_gaussian_splat: bool,
    pub store_node: String,
}

impl MarketplaceItem {
    pub fn default_catalog() -> Vec<Self> {
        vec![
            Self {
                id: "brembo-carbon-kit".into(),
                title: "Brembo Carbon-Ceramic Calipers".into(),
                description: "High-precision 6-piston brake kit with Rapier3D physics collision hull.".into(),
                price_amount: 450.0,
                price_currency: "USDC".into(),
                is_gaussian_splat: true,
                store_node: "Neo-Tokyo Performance Garage".into(),
            },
            Self {
                id: "pelagic-worker-compute".into(),
                title: "Kuroshio Pelagic Compute Node".into(),
                description: "24-hour dedicated GPU compute culling & HZB occlusion worker allocation.".into(),
                price_amount: 120.0,
                price_currency: "CYAN".into(),
                is_gaussian_splat: false,
                store_node: "Gyre Abyssal Pool".into(),
            },
            Self {
                id: "nautilus-vip-pass".into(),
                title: "Nautilus Nightclub VIP Pass".into(),
                description: "Unlocks 3D diegetic lounge, low-latency Siren Frequency audio booth & lounge.".into(),
                price_amount: 80.0,
                price_currency: "CYAN".into(),
                is_gaussian_splat: true,
                store_node: "Club Nautilus".into(),
            },
            Self {
                id: "quantum-hyperdrive-core".into(),
                title: "Sub-Oceanic Ion Thruster Array".into(),
                description: "Propulsion upgrade for Nautilus tactical surface submersibles.".into(),
                price_amount: 950.0,
                price_currency: "USDC".into(),
                is_gaussian_splat: true,
                store_node: "Pelagic Skunkworks".into(),
            },
        ]
    }
}

/// A canonical host from The Seven Daughters of the Siren Frequency 24/7 Theater Radio.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SevenDaughtersRadioHost {
    pub daughter_index: u8, // 1..=7
    pub name: String,
    pub title: String,
    pub callsign: String,
    pub primary_genre: String,
    pub harmonic_frequency_hz: f32,
    pub shift_hours: String,
    pub persona_bio: String,
    pub on_air_catchphrase: String,
}

impl SevenDaughtersRadioHost {
    pub fn roster() -> Vec<Self> {
        vec![
            Self {
                daughter_index: 1,
                name: "Maia".into(),
                title: "The Dawn Siren".into(),
                callsign: "SIREN-01-MAIA".into(),
                primary_genre: "Deep Oceanic Ambient / Horizon Chill".into(),
                harmonic_frequency_hz: 432.0,
                shift_hours: "04:00 - 08:00 (Dawn Shift)".into(),
                persona_bio: "The eldest daughter; awakens the archipelago with resonant 432Hz sine waves and calm, meditative oceanic swells.".into(),
                on_air_catchphrase: "Breathing with the tides. Maia on the early horizon.".into(),
            },
            Self {
                daughter_index: 2,
                name: "Alcyone".into(),
                title: "The High-Seas Pulse".into(),
                callsign: "SIREN-02-ALCYONE".into(),
                primary_genre: "Cyberpunk D&B / High-Speed Breakbeats".into(),
                harmonic_frequency_hz: 528.0,
                shift_hours: "08:00 - 12:00 (Morning Rush)".into(),
                persona_bio: "High-octane storm navigator; fuels courier highway dashes, speed freaks, and factory assembly lines.".into(),
                on_air_catchphrase: "Max throttle, no brake fade. Alcyone pushing your rpm to the redline.".into(),
            },
            Self {
                daughter_index: 3,
                name: "Asterope".into(),
                title: "The Frontline Anchor".into(),
                callsign: "SIREN-03-ASTEROPE".into(),
                primary_genre: "Tactical Deep House & Frontline Dispatches".into(),
                harmonic_frequency_hz: 639.0,
                shift_hours: "12:00 - 16:00 (Midday Tactical)".into(),
                persona_bio: "Tactical liaison; mixes rhythmic 4-on-the-floor grooves with live sector captures, weather alerts, and drone telemetry.".into(),
                on_air_catchphrase: "Radar sweep clean, beat locked in. Asterope holding the central frequency.".into(),
            },
            Self {
                daughter_index: 4,
                name: "Celaeno".into(),
                title: "The Karman Storm Chaser".into(),
                callsign: "SIREN-04-CELAENO".into(),
                primary_genre: "Glitch / Industrial Bass / Breakcore".into(),
                harmonic_frequency_hz: 741.0,
                shift_hours: "16:00 - 20:00 (Twilight Vortex)".into(),
                persona_bio: "Broadcasts from orbital perimeters; alerts pilots to Karman vortex boundary shifts with ferocious distortion and sub-bass grit.".into(),
                on_air_catchphrase: "Vortex perimeter collapsing in three... two... drop the bass.".into(),
            },
            Self {
                daughter_index: 5,
                name: "Electra".into(),
                title: "The Neon Siren".into(),
                callsign: "SIREN-05-ELECTRA".into(),
                primary_genre: "Vocal Trance / Eurobeat / Club Atlantis".into(),
                harmonic_frequency_hz: 852.0,
                shift_hours: "20:00 - 00:00 (Prime Nightclub)".into(),
                persona_bio: "Resident DJ of the Atlantis Underground; runs the live listener tipping state channels and celebratory dancefloors.".into(),
                on_air_catchphrase: "Glowing bioluminescent under the neon strobes. Electra spinning till the floor melts.".into(),
            },
            Self {
                daughter_index: 6,
                name: "Taygete".into(),
                title: "The Abyssal Echo".into(),
                callsign: "SIREN-06-TAYGETE".into(),
                primary_genre: "Darkwave / Minimal Techno / Sub-Pelagic Drone".into(),
                harmonic_frequency_hz: 963.0,
                shift_hours: "00:00 - 02:00 (Deep Abyss)".into(),
                persona_bio: "Transmits from the deep ocean trenches; weaves hypnotic analog modular synths and cryptic oceanic lore.".into(),
                on_air_catchphrase: "Descending below the photic zone. Taygete guiding you through the black water.".into(),
            },
            Self {
                daughter_index: 7,
                name: "Merope".into(),
                title: "The Starlight Harbor".into(),
                callsign: "SIREN-07-MEROPE".into(),
                primary_genre: "Lo-Fi Beats / Neo-Acoustic Safe Harbor".into(),
                harmonic_frequency_hz: 396.0,
                shift_hours: "02:00 - 04:00 (Witching Hour Calm)".into(),
                persona_bio: "The youngest daughter; plays soft tape-saturated keys and acoustic lullabies welcoming night drivers back to Home Nodes.".into(),
                on_air_catchphrase: "Dock your vehicle, power down the thrusters. Merope has the night watch.".into(),
            },
        ]
    }

    /// Returns the canonical Daughter on-air for the given 24-hour clock hour (`0..=23`).
    pub fn active_for_hour(hour_24: u8) -> Self {
        let roster = Self::roster();
        let idx = match hour_24 % 24 {
            4..=7 => 0,   // Maia (04:00 - 08:00)
            8..=11 => 1,  // Alcyone (08:00 - 12:00)
            12..=15 => 2, // Asterope (12:00 - 16:00)
            16..=19 => 3, // Celaeno (16:00 - 20:00)
            20..=23 => 4, // Electra (20:00 - 00:00)
            0..=1 => 5,   // Taygete (00:00 - 02:00)
            _ => 6,       // Merope (02:00 - 04:00)
        };
        roster[idx].clone()
    }

    /// Returns the stream URL for this Daughter, routed through the Club's Atlantis Raspberry Pi node
    /// on the local network (`http://<pi_lan_host>/live.mp3?daughter=<idx>`) or upstream HTTPS stream.
    pub fn stream_url(&self, club_pi_lan_host: Option<&str>) -> String {
        if let Some(host) = club_pi_lan_host {
            if !host.trim().is_empty() {
                return format!(
                    "http://{}/live.mp3?daughter={}&callsign={}",
                    host.trim(),
                    self.daughter_index,
                    self.name.to_lowercase()
                );
            }
        }
        self.upstream_https_url().to_string()
    }

    /// Direct HTTPS audio stream URL for browser / external fallback playback.
    pub fn upstream_https_url(&self) -> &'static str {
        match self.daughter_index {
            1 => "https://stream.nightride.fm/chillsynth.mp3",
            2 => "https://stream.nightride.fm/nightride.mp3",
            3 => "https://ice2.somafm.com/secretagent-128-mp3",
            4 => "https://stream.nightride.fm/darksynth.mp3",
            5 => "https://stream.nightride.fm/datawave.mp3",
            6 => "https://ice2.somafm.com/groovesalad-128-mp3",
            _ => "https://radio.plaza.one/mp3",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TheaterRadioState {
    pub is_playing: bool,
    pub track_title: String,
    pub dj_name: String,
    pub stream_url: String,
    pub volume: f32,
    pub sabine_rt60_seconds: f32,
    pub sample_rate_hz: u32,
    pub spatial_emitter_pos: [f32; 3],
    pub active_daughter: SevenDaughtersRadioHost,
    /// Identifier of the Club's Atlantis Node on the local network (e.g. Raspberry Pi 5).
    pub club_node_id: String,
    /// LAN IP:Port of the Club's Atlantis Raspberry Pi node hosting the 24/7 radio process.
    pub club_pi_lan_host: String,
    /// When true, the 7 Daughters Radio is automatically bound to the Club's Atlantis Pi node
    /// and stays running whenever the Atlantis daemon is active on the Pi.
    pub auto_bound_to_club_pi: bool,
    /// Reflects whether the Club's Atlantis node daemon on the Pi is currently online & running.
    pub club_pi_daemon_online: bool,
}

impl Default for TheaterRadioState {
    fn default() -> Self {
        let default_daughter = SevenDaughtersRadioHost::active_for_hour(12);
        let pi_host = "10.0.0.237:8080".to_string();
        let stream_url = default_daughter.stream_url(Some(&pi_host));
        Self {
            is_playing: true,
            track_title: format!(
                "{} • {:.0} Hz",
                default_daughter.primary_genre, default_daughter.harmonic_frequency_hz
            ),
            dj_name: format!(
                "Daughter #{}: {} — {}",
                default_daughter.daughter_index, default_daughter.name, default_daughter.title
            ),
            stream_url,
            volume: 0.85,
            sabine_rt60_seconds: 1.09,
            sample_rate_hz: 48000,
            spatial_emitter_pos: [0.0, 2.5, -5.0],
            active_daughter: default_daughter,
            club_node_id: "atlantis-pi-home-1".into(),
            club_pi_lan_host: pi_host,
            auto_bound_to_club_pi: true,
            club_pi_daemon_online: true,
        }
    }
}

impl TheaterRadioState {
    pub fn toggle_playback(&mut self) -> bool {
        self.is_playing = !self.is_playing;
        self.is_playing
    }

    pub fn set_volume(&mut self, vol: f32) {
        self.volume = vol.clamp(0.0, 1.0);
    }

    fn refresh_stream_url(&mut self) {
        if self.auto_bound_to_club_pi && self.club_pi_daemon_online {
            self.stream_url = self.active_daughter.stream_url(Some(&self.club_pi_lan_host));
        } else {
            self.stream_url = self.active_daughter.upstream_https_url().to_string();
        }
    }

    /// Synchronizes the 7 Daughters Radio state with the Club's Atlantis Raspberry Pi node on the LAN.
    /// Whenever the Atlantis daemon is running on the Pi and `auto_bound_to_club_pi` is enabled,
    /// the radio process is automatically marked online and bound to the Pi's LAN stream.
    pub fn sync_with_club_pi_node(&mut self, is_pi_atlantis_running: bool, pi_lan_host: &str) {
        self.club_pi_daemon_online = is_pi_atlantis_running;
        if !pi_lan_host.trim().is_empty() {
            self.club_pi_lan_host = pi_lan_host.trim().to_string();
        }
        if self.auto_bound_to_club_pi && self.club_pi_daemon_online {
            self.is_playing = true;
        }
        self.refresh_stream_url();
    }

    /// Cycles on-air host to the next daughter in the 7-Daughter sisterhood (round-robin turn).
    pub fn cycle_next_daughter(&mut self) -> &SevenDaughtersRadioHost {
        let roster = SevenDaughtersRadioHost::roster();
        let current_idx = (self.active_daughter.daughter_index as usize) % roster.len();
        self.active_daughter = roster[current_idx].clone();
        self.dj_name = format!(
            "Daughter #{}: {} — {}",
            self.active_daughter.daughter_index,
            self.active_daughter.name,
            self.active_daughter.title
        );
        self.track_title = format!(
            "{} • {:.0} Hz",
            self.active_daughter.primary_genre, self.active_daughter.harmonic_frequency_hz
        );
        self.refresh_stream_url();
        &self.active_daughter
    }

    /// Explicitly switches on-air host to one of the 7 daughters (index 1..=7).
    pub fn set_daughter_by_index(&mut self, index: u8) -> bool {
        let roster = SevenDaughtersRadioHost::roster();
        if let Some(d) = roster.into_iter().find(|d| d.daughter_index == index) {
            self.dj_name = format!("Daughter #{}: {} — {}", d.daughter_index, d.name, d.title);
            self.track_title = format!("{} • {:.0} Hz", d.primary_genre, d.harmonic_frequency_hz);
            self.active_daughter = d;
            self.refresh_stream_url();
            true
        } else {
            false
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CinemaServerOption {
    pub name: String,
    pub url: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CinemaScheduleSlot {
    pub slot: String,
    pub title: String,
    pub genre: String,
    pub file: String,
    pub embed_url: String,
    pub alt_servers: Vec<CinemaServerOption>,
    pub status: String,
    pub is_embed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CinemaTheaterState {
    pub room_center_enu: [f32; 3],
    pub room_half_extents_m: [f32; 2],
    pub screen_anchor_enu: [f32; 3],
    pub anchor_geo_lat_lon_alt: [f64; 3],
    pub cinema_url: String,
    pub embed_url: String,
    pub schedule_api_url: String,
    pub stream_base_url: String,
    pub sabine_rt60_seconds: f32,
    pub is_viewing_active: bool,
    pub is_player_inside_area: bool,
    pub active_slot_index: usize,
    pub active_server_index: usize,
    pub active_title: String,
    pub active_slot_label: String,
    pub active_source_url: String,
    pub slots: Vec<CinemaScheduleSlot>,
}

impl Default for CinemaTheaterState {
    fn default() -> Self {
        let slots = Self::default_schedule();
        let active_title = slots
            .first()
            .map(|s| s.title.clone())
            .unwrap_or_else(|| "Flubber (1997)".into());
        let active_slot_label = slots
            .first()
            .map(|s| s.slot.clone())
            .unwrap_or_else(|| "NOW PLAYING".into());
        let active_source_url = slots
            .first()
            .map(|s| s.embed_url.clone())
            .unwrap_or_else(|| "https://vidsrc.to/embed/movie/tt0119137".into());

        Self {
            room_center_enu: [9.0, 0.0, -39.5],
            room_half_extents_m: [4.75, 4.0],
            screen_anchor_enu: [9.0, 2.25, -43.35],
            anchor_geo_lat_lon_alt: [
                nautilus_world::ATLANTIS_HOME.lat_deg,
                nautilus_world::ATLANTIS_HOME.lon_deg,
                nautilus_world::ATLANTIS_HOME.alt_meters,
            ],
            cinema_url: "http://127.0.0.1:8085/tr7n7t7".into(),
            embed_url: "http://127.0.0.1:8085/tr7n7t7/embed".into(),
            schedule_api_url: "http://127.0.0.1:8085/api/schedule".into(),
            stream_base_url: "http://127.0.0.1:8085/stream/".into(),
            sabine_rt60_seconds: 0.71,
            is_viewing_active: false,
            is_player_inside_area: false,
            active_slot_index: 0,
            active_server_index: 0,
            active_title,
            active_slot_label,
            active_source_url,
            slots,
        }
    }
}

impl CinemaTheaterState {
    pub fn default_schedule() -> Vec<CinemaScheduleSlot> {
        vec![
            CinemaScheduleSlot {
                slot: "NOW PLAYING".into(),
                title: "Flubber (1997)".into(),
                genre: "Family / Sci-Fi Comedy • Starring Robin Williams".into(),
                file: "Flubber.1997.720p.mp4".into(),
                embed_url: "https://vidsrc.to/embed/movie/tt0119137".into(),
                alt_servers: vec![
                    CinemaServerOption {
                        name: "Server 1 (VidSrc Pro)".into(),
                        url: "https://vidsrc.to/embed/movie/tt0119137".into(),
                    },
                    CinemaServerOption {
                        name: "Server 2 (VidSrc Core)".into(),
                        url: "https://vidsrc.me/embed/movie?imdb=tt0119137".into(),
                    },
                    CinemaServerOption {
                        name: "Server 3 (VidPlay)".into(),
                        url: "https://vidup.to/movie/tt0119137".into(),
                    },
                    CinemaServerOption {
                        name: "Server 4 (VidCore)".into(),
                        url: "https://vidcore.net/movie/tt0119137".into(),
                    },
                ],
                status: "MASTER ROTATION • CLOUD SYNDICATE".into(),
                is_embed: true,
            },
            CinemaScheduleSlot {
                slot: "18:45 - 20:30".into(),
                title: "Atlantis: The Lost Empire".into(),
                genre: "Animation / Adventure".into(),
                file: "Atlantis The Lost Empire.mkv".into(),
                embed_url: String::new(),
                alt_servers: Vec::new(),
                status: "UP NEXT (LOCAL DISK)".into(),
                is_embed: false,
            },
            CinemaScheduleSlot {
                slot: "20:30 - 22:45".into(),
                title: "The Fast and the Furious (2001)".into(),
                genre: "Action / Street Racing".into(),
                file: "2001 the fast and furious.mp4".into(),
                embed_url: String::new(),
                alt_servers: Vec::new(),
                status: "SCHEDULED (LOCAL DISK)".into(),
                is_embed: false,
            },
            CinemaScheduleSlot {
                slot: "22:45 - 01:00".into(),
                title: "Avengers: Infinity War".into(),
                genre: "Sci-Fi / Marvel Blockbuster".into(),
                file: "Avengers.Infinity.War.2018.1080p.WEBRip.x264-[YTS.AM].mp4".into(),
                embed_url: String::new(),
                alt_servers: Vec::new(),
                status: "SCHEDULED (LOCAL DISK)".into(),
                is_embed: false,
            },
        ]
    }

    pub fn select_slot(&mut self, index: usize) -> bool {
        let Some(slot) = self.slots.get(index) else {
            return false;
        };
        self.active_slot_index = index;
        self.active_server_index = 0;
        self.active_title = slot.title.clone();
        self.active_slot_label = slot.slot.clone();
        self.active_source_url = if slot.is_embed {
            slot.alt_servers
                .first()
                .map(|s| s.url.clone())
                .filter(|u| !u.is_empty())
                .unwrap_or_else(|| slot.embed_url.clone())
        } else {
            format!("{}{}", self.stream_base_url, slot.file)
        };
        true
    }

    pub fn select_server(&mut self, index: usize) -> bool {
        let Some(slot) = self.slots.get(self.active_slot_index) else {
            return false;
        };
        let Some(server) = slot.alt_servers.get(index) else {
            return false;
        };
        self.active_server_index = index;
        self.active_source_url = server.url.clone();
        true
    }

    pub fn is_in_viewing_area(&self, local_x: f32, local_z: f32) -> bool {
        (local_x - self.room_center_enu[0]).abs() <= self.room_half_extents_m[0]
            && (local_z - self.room_center_enu[2]).abs() <= self.room_half_extents_m[1]
    }

    pub fn update_player_position(&mut self, local_x: f32, local_z: f32) -> bool {
        let inside = self.is_in_viewing_area(local_x, local_z);
        self.is_player_inside_area = inside;
        inside
    }

    pub fn set_viewing_active(&mut self, active: bool) -> bool {
        self.is_viewing_active = active;
        self.is_viewing_active
    }
}
