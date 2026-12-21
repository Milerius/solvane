//! The outdoor environment is a pure projection of the free-world tick.
//! Querying or skipping frames never consumes a weather draw.

use serde::Serialize;

/// Fixed step shared by the authoritative room and the environment.
pub const TICK_MS: u16 = 100;
const MINUTE: u64 = 60_000 / TICK_MS as u64;
/// One full day, starting at dawn.
pub const DAY_TICKS: u64 = 48 * MINUTE;
const WINDOW: u64 = 3 * MINUTE;
const FADE: u64 = MINUTE / 4;

/// Climate profiles are independent of map and network IDs.
#[derive(Clone, Copy, Debug)]
pub enum Biome {
    /// Sheltered starter island.
    SkyIsland,
    /// Open mainland plains.
    Lowlands,
    /// Misty coastal wetlands.
    Marsh,
    /// High forest.
    Canopy,
}

/// Visible regional effects.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
pub enum Weather {
    /// Clear skies.
    SunlitBreeze,
    /// Windborne blossom.
    PetalGusts,
    /// Low fog.
    MorningMist,
    /// Mountain showers.
    AlpineRain,
}

/// One weather effect fades to zero before a different effect fades in.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
pub struct Forecast {
    /// Active effect.
    pub kind: Weather,
    /// Smoothstep envelope from 0 to 1000 inclusive.
    pub intensity_permille: u16,
}

impl Biome {
    fn effect(self, slot: u64) -> Weather {
        // Cumulative weights out of 20. Each stride is coprime to 20,
        // visiting each weight once per hour, offset from the 48-minute day.
        let (stride, offset, [clear, petals, mist]) = match self {
            Self::SkyIsland => (7, 0, [8, 14, 19]),
            Self::Lowlands => (9, 4, [9, 13, 17]),
            Self::Marsh => (7, 10, [2, 3, 12]),
            Self::Canopy => (9, 15, [9, 11, 12]),
        };
        let draw = (slot % 20 * stride + offset) % 20;
        if draw < clear {
            Weather::SunlitBreeze
        } else if draw < petals {
            Weather::PetalGusts
        } else if draw < mist {
            Weather::MorningMist
        } else {
            Weather::AlpineRain
        }
    }
}

fn smoothstep(ticks: u64) -> u16 {
    let t = ticks * 1000 / FADE;
    u16::try_from(t * t * (3000 - 2 * t) / 1_000_000).unwrap_or_default()
}

/// A snapshot of the shared sky at one simulation tick.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EnvironmentState {
    /// Absolute simulation tick, independent of any lighting preview.
    pub tick: u64,
    /// Progress through the day, from 0 through 999.
    pub day_phase_permille: u16,
}

impl EnvironmentState {
    /// Reduce before scaling so even the final u64 tick is well-defined.
    pub fn at_tick(tick: u64) -> Self {
        Self {
            tick,
            day_phase_permille: u16::try_from(tick % DAY_TICKS * 1000 / DAY_TICKS)
                .unwrap_or_default(),
        }
    }

    /// Stable phase key for the lighting and ambience presets.
    pub fn phase(self) -> &'static str {
        match self.day_phase_permille {
            0..180 => "Dawn",
            180..360 => "Morning",
            360..580 => "Noon",
            580..740 => "Sunset",
            740..840 => "Twilight",
            _ => "LanternNight",
        }
    }

    /// Light lanterns from late sunset until the end of early dawn.
    pub fn lanterns_on(self) -> bool {
        !(140..720).contains(&self.day_phase_permille)
    }

    /// Solar altitude in degrees, negative below the horizon.
    pub fn sun_elevation_deg(self) -> f64 {
        self.light_curve([-16, 0, 13, 58, 72, 47, 0, -18, -32, -16])
    }

    /// Clockwise degrees from north. Sunrise is east, sunset west.
    pub fn sun_azimuth_deg(self) -> f64 {
        self.light_curve([58, 90, 110, 150, 180, 214, 270, 308, 360, 418]) % 360.0
    }

    /// Warm light contribution in [0, 1], strongest at sunrise and sunset.
    pub fn ambient_warmth(self) -> f64 {
        self.light_curve([15, 100, 85, 55, 45, 70, 100, 10, 0, 15]) / 100.0
    }

    fn light_curve(self, values: [i16; 10]) -> f64 {
        const TIMES: [u16; 10] = [0, 90, 180, 360, 470, 580, 720, 840, 930, 1000];
        let time = self.day_phase_permille.min(999);
        let i = TIMES.partition_point(|&at| at <= time) - 1;
        let t = f64::from(time - TIMES[i]) / f64::from(TIMES[i + 1] - TIMES[i]);
        f64::from(values[i]) + t * f64::from(values[i + 1] - values[i])
    }

    /// Regional weather at the absolute tick, including a 15-second fade
    /// on either side of a change. Adjacent equal slots stay at full strength.
    pub fn weather(self, biome: Biome) -> Forecast {
        let slot = self.tick / WINDOW;
        let elapsed = self.tick % WINDOW;
        let kind = biome.effect(slot);
        let intensity_permille = if elapsed < FADE && biome.effect(slot + 19) != kind {
            smoothstep(elapsed)
        } else if WINDOW - elapsed < FADE && biome.effect(slot + 1) != kind {
            smoothstep(WINDOW - elapsed)
        } else {
            1000
        };
        Forecast {
            kind,
            intensity_permille,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_cycles_are_monotone_until_wrap_and_replay_exactly() {
        assert_eq!(DAY_TICKS * u64::from(TICK_MS), 48 * 60_000);
        let mut previous = 0;
        for tick in 0..DAY_TICKS {
            let state = EnvironmentState::at_tick(tick);
            let time = state.day_phase_permille;
            assert!(time < 1000 && time >= previous && time <= previous + 1);
            assert_eq!(
                time,
                EnvironmentState::at_tick(tick + DAY_TICKS).day_phase_permille
            );
            assert_eq!(state.lanterns_on(), !(140..720).contains(&time));
            assert!((0.0..=1.0).contains(&state.ambient_warmth()));
            assert!((0.0..360.0).contains(&state.sun_azimuth_deg()));
            assert!((-90.0..=90.0).contains(&state.sun_elevation_deg()));
            previous = time;
        }
        assert_eq!(previous, 999);
        assert!(EnvironmentState::at_tick(u64::MAX).day_phase_permille < 1000);
    }

    #[test]
    fn boundaries_and_solar_path() {
        for (start, end, phase) in [
            (0, 179, "Dawn"),
            (180, 359, "Morning"),
            (360, 579, "Noon"),
            (580, 739, "Sunset"),
            (740, 839, "Twilight"),
            (840, 999, "LanternNight"),
        ] {
            for day_phase_permille in [start, end] {
                assert_eq!(
                    EnvironmentState {
                        tick: 0,
                        day_phase_permille
                    }
                    .phase(),
                    phase
                );
            }
        }
        for (time, elevation, azimuth) in [
            (90, 0., 90.),
            (470, 72., 180.),
            (720, 0., 270.),
            (930, -32., 0.),
        ] {
            let sky = EnvironmentState {
                tick: 0,
                day_phase_permille: time,
            };
            assert!((sky.sun_elevation_deg() - elevation).abs() < f64::EPSILON);
            assert!((sky.sun_azimuth_deg() - azimuth).abs() < f64::EPSILON);
        }
    }

    #[test]
    fn every_biome_has_exact_hourly_weights_and_smooth_repeatable_transitions() {
        for (biome, weights) in [
            (Biome::SkyIsland, [8, 6, 5, 1]),
            (Biome::Lowlands, [9, 4, 4, 3]),
            (Biome::Marsh, [2, 1, 9, 8]),
            (Biome::Canopy, [9, 2, 1, 8]),
        ] {
            let forecast = |t| EnvironmentState::at_tick(t).weather(biome);
            let mut counts = [0; 4];
            let mut prev = forecast(20 * WINDOW - 1);
            for tick in 0..20 * WINDOW {
                let current = forecast(tick);
                assert_eq!(current, forecast(tick + 20 * WINDOW));
                assert!(current.intensity_permille <= 1000);
                assert!(prev.intensity_permille.abs_diff(current.intensity_permille) <= 11);
                if current.kind != prev.kind {
                    assert_eq!(
                        (prev.intensity_permille, current.intensity_permille),
                        (0, 0)
                    );
                    assert_eq!(forecast(tick + FADE / 2).intensity_permille, 500);
                }
                if tick % WINDOW == WINDOW / 2 {
                    assert_eq!(current.intensity_permille, 1000);
                    counts[current.kind as usize] += 1;
                }
                prev = current;
            }
            assert_eq!(counts, weights);
        }
    }
}
