//! Lighting overrides only affect the HTTP projection. The room keeps ticking.
use super::{Auth, Failure};
use axum::{
    Json,
    extract::{State, rejection::JsonRejection},
    http::StatusCode,
};
use serde::Deserialize;
use serde_json::{Value, json};
use sim_core::world_time::{Biome, EnvironmentState, Forecast, Weather};
use std::sync::{Arc, atomic::Ordering};

#[derive(Default, Clone, Copy)]
pub(super) struct Preview {
    time: Option<u16>,
    weather: Option<Weather>,
}

impl Preview {
    fn snapshot(self, auth: &Auth) -> Json<Value> {
        let tick = auth.accounts.runtime.world_tick.load(Ordering::Relaxed);
        let mut sky = EnvironmentState::at_tick(tick);
        if let Some(time) = self.time {
            sky.day_phase_permille = time;
        }
        let forecast = |biome| match self.weather {
            Some(kind) => Forecast {
                kind,
                intensity_permille: 1000,
            },
            None => sky.weather(biome),
        };
        Json(json!({
            "tick":sky.tick, "day_phase_permille":sky.day_phase_permille, "phase":sky.phase(),
            "sun_elevation_deg":sky.sun_elevation_deg(), "sun_azimuth_deg":sky.sun_azimuth_deg(),
            "ambient_warmth":sky.ambient_warmth(), "lanterns_on":sky.lanterns_on(),
            "weather_by_zone":{
                "dawnbreak":forecast(Biome::SkyIsland), "valdoria":forecast(Biome::Lowlands),
                "solmere":forecast(Biome::Marsh), "aethelwood":forecast(Biome::Canopy),
            },
            "override_active":self.time.is_some() || self.weather.is_some()
        }))
    }
}

pub(super) async fn read(State(auth): State<Arc<Auth>>) -> Json<Value> {
    let sky = *auth.sky.lock().await;
    sky.snapshot(&auth)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Change {
    #[serde(alias = "phase")]
    time: Option<String>,
    weather: Option<String>,
    #[serde(default, alias = "clear")]
    reset: bool,
}

impl Change {
    fn apply(self, mut sky: Preview) -> Result<Preview, Failure> {
        let invalid = (StatusCode::BAD_REQUEST, "invalid_environment");
        if self.reset {
            return if self.time.is_none() && self.weather.is_none() {
                Ok(Preview::default())
            } else {
                Err(invalid)
            };
        }
        if self.time.is_none() && self.weather.is_none() {
            return Err(invalid);
        }
        if let Some(time) = self.time {
            sky.time = Some(match time.as_str() {
                "dawn" => 90,
                "morning" => 270,
                "noon" => 470,
                "sunset" => 680,
                "twilight" => 790,
                "night" => 930,
                _ => return Err(invalid),
            });
        }
        if let Some(weather) = self.weather {
            sky.weather = Some(match weather.as_str() {
                "clear" => Weather::SunlitBreeze,
                "petals" => Weather::PetalGusts,
                "mist" => Weather::MorningMist,
                "rain" => Weather::AlpineRain,
                _ => return Err(invalid),
            });
        }
        Ok(sky)
    }
}

pub(super) async fn preview(
    State(auth): State<Arc<Auth>>,
    payload: Result<Json<Change>, JsonRejection>,
) -> Result<Json<Value>, Failure> {
    if auth.production() {
        return Err((StatusCode::FORBIDDEN, "environment_disabled"));
    }
    let Json(change) = payload.map_err(|_| (StatusCode::BAD_REQUEST, "invalid_environment"))?;
    let mut sky = auth.sky.lock().await;
    *sky = change.apply(*sky)?;
    Ok(sky.snapshot(&auth))
}
