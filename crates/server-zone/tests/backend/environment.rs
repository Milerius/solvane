use super::{Fixture, Result};
use futures_util::StreamExt;
use serde_json::json;
use sim_core::world_time::{Biome, EnvironmentState};

const GET: &str = "/api/environment";
const SET: &str = "/api/dev/environment";

#[tokio::test]
async fn production_environment_is_public_and_rejects_all_override_requests() -> Result {
    let fixture = Fixture::new()?;
    let app = fixture.start(true)?;
    for body in [json!({"time":"night"}), json!({"reset":true}), json!({})] {
        assert_eq!(app.http(SET, "", Some(body)).await?.status(), 403);
    }
    let live = app.json(GET, "", None).await?;
    assert_eq!(live["override_active"], false);
    Ok(())
}

#[tokio::test]
async fn previews_compose_atomically_and_reset_to_the_running_room_clock() -> Result {
    let fixture = Fixture::new()?;
    let app = fixture.start(false)?;
    let live = app.json(GET, "", None).await?;
    let start = live["tick"].as_u64().ok_or("start tick")?;
    assert_eq!(live["override_active"], false);
    for (time, phase, lights) in [
        ("dawn", "Dawn", true),
        ("morning", "Morning", false),
        ("noon", "Noon", false),
        ("sunset", "Sunset", false),
        ("twilight", "Twilight", true),
        ("night", "LanternNight", true),
    ] {
        let res = app.json(SET, "", Some(json!({"time":time}))).await?;
        assert_eq!(res["phase"], phase);
        assert_eq!(res["lanterns_on"], lights);
        assert_eq!(res["override_active"], true);
    }
    for (weather, kind) in [
        ("clear", "SunlitBreeze"),
        ("mist", "MorningMist"),
        ("petals", "PetalGusts"),
        ("rain", "AlpineRain"),
    ] {
        app.json(SET, "", Some(json!({"weather":weather}))).await?;
        let sky = app.json(GET, "", None).await?;
        assert_eq!(sky["phase"], "LanternNight");
        for key in ["dawnbreak", "valdoria", "solmere", "aethelwood"] {
            assert_eq!(
                sky["weather_by_zone"][key],
                json!({"kind":kind,"intensity_permille":1000})
            );
        }
    }
    for invalid in [
        json!({}),
        json!({"time":"noon","weather":"snow"}),
        json!({"time":"late"}),
        json!({"reset":true,"time":"noon"}),
    ] {
        assert_eq!(app.http(SET, "", Some(invalid)).await?.status(), 400);
    }
    let sky = app.json(GET, "", None).await?;
    assert_eq!(sky["phase"], "LanternNight");
    assert_eq!(sky["weather_by_zone"]["valdoria"]["kind"], "AlpineRain");
    // A real snapshot fences the HTTP observation after at least one room step.
    let mut client = app.socket(&app.guest().await?).await?;
    super::join(&mut client).await?;
    let message = tokio::time::timeout(super::Duration::from_secs(3), client.next())
        .await?
        .ok_or("no frame")??;
    assert!(matches!(
        proto::decode_world_server(&message.into_data())?,
        proto::WorldServerEnvelope::Snapshot { .. }
    ));
    let reset = app.json(SET, "", Some(json!({"reset":true}))).await?;
    assert_eq!(reset["override_active"], false);
    check_live(&app.json(GET, "", None).await?, start)
}

fn check_live(live: &serde_json::Value, start: u64) -> Result {
    let tick = live["tick"].as_u64().ok_or("current tick")?;
    assert!(tick > start);
    let expected = EnvironmentState::at_tick(tick);
    assert_eq!(live["override_active"], false);
    assert_eq!(live["day_phase_permille"], expected.day_phase_permille);
    assert_eq!(live["phase"], expected.phase());
    assert_eq!(
        live["sun_elevation_deg"],
        json!(expected.sun_elevation_deg())
    );
    assert_eq!(live["sun_azimuth_deg"], json!(expected.sun_azimuth_deg()));
    assert_eq!(live["ambient_warmth"], json!(expected.ambient_warmth()));
    assert_eq!(live["lanterns_on"], expected.lanterns_on());
    for (key, biome) in [
        ("dawnbreak", Biome::SkyIsland),
        ("valdoria", Biome::Lowlands),
        ("solmere", Biome::Marsh),
        ("aethelwood", Biome::Canopy),
    ] {
        assert_eq!(live["weather_by_zone"][key], json!(expected.weather(biome)));
    }
    Ok(())
}
