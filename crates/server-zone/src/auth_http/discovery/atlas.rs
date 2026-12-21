//! Static atlas layers. Coordinates are in world metres, with the original
//! millimetres retained for exact comparisons with encounter and travel data.

use super::{CharId, FAMILIES, Failure};
use axum::{
    http::{StatusCode, header},
    response::IntoResponse,
};
use kernel::{RegionId, SpaceId, WorldPos};
use serde_json::{Value, json};
use sim_core::{MobSnapshot, dawnbreak_map as isle, zone_registry::MAINLAND_STATIONS};
use std::{collections::BTreeSet, sync::OnceLock};

fn mainland(region: RegionId) -> &'static str {
    match region {
        RegionId::Valdoria => "valdoria",
        RegionId::Solmere => "solmere",
        RegionId::Aethelwood => "aethelwood",
    }
}

fn locate(row: &mut Value, region: Option<RegionId>, pos: WorldPos) {
    let (space, zone) = match region {
        Some(id) => (SpaceId::Exterior, mainland(id)),
        None => (SpaceId::Dawnbreak, "dawnbreak"),
    };
    row["space"] = json!(space);
    row["zone_id"] = json!(zone);
    row["x_mm"] = json!(pos.x_mm);
    row["z_mm"] = json!(pos.z_mm);
    row["x"] = json!(f64::from(pos.x_mm) / 1000.0);
    row["z"] = json!(f64::from(pos.z_mm) / 1000.0);
}

fn territories(patrols: &[MobSnapshot]) -> Vec<Value> {
    let mut rows = vec![];
    // Mixed patrols contribute one anchor per distinct family. The Crypt
    // entrance belongs to the dungeon layer, not a roaming boss territory.
    for mob in patrols.iter().filter(|m| m.id != sim_core::SILENT_CRYPT) {
        let region = sim_core::ROAMING_MOBS
            .get(usize::from(mob.id))
            .map(|m| m.region);
        let families = mob
            .pack
            .members
            .iter()
            .take(usize::from(mob.pack.count))
            .map(|m| server_db::FAMILY_BY_KIND[usize::from(m.kind)])
            .collect::<BTreeSet<_>>();
        for family in families {
            let mut row = json!({"family_id":FAMILIES[family].0,"pack_id":mob.id});
            locate(&mut row, region, mob.pos);
            rows.push(row);
        }
    }
    rows
}

pub(super) fn add_layers(data: &mut Value, patrols: &[MobSnapshot]) {
    // All destinations are on the mainland. Keeping the space explicit lets
    // the atlas list travel destinations without drawing a warp on the island.
    data["waystones"] = json!(sim_core::WAYSTONES.map(|(region, pos)| {
        let mut row = json!({"region_id":region as u8,"attunement_bit":region.bit()});
        locate(&mut row, Some(region), pos);
        row
    }));
    data["family_territories"] = Value::Array(territories(patrols));
    let stations = isle::WORKSHOPS.iter().chain(&MAINLAND_STATIONS);
    for (id, (row, stand)) in data["workshops"]
        .as_array_mut()
        .into_iter()
        .flatten()
        .zip(stations)
        .enumerate()
    {
        let region = id
            .checked_sub(isle::WORKSHOPS.len())
            .map(|i| sim_core::WAYSTONES[i].0);
        locate(row, region, stand.pos);
        row["station_id"] = json!(id);
        row["district"] = json!(stand.district);
        row["radius_mm"] = json!(stand.radius_mm);
    }
}

fn island_json() -> serde_json::Result<String> {
    let mut data: Value = serde_json::from_str(include_str!(
        "../../../../../assets/runtime/dawnbreak_v2_meta.json"
    ))?;
    let patrols = sim_core::CombatRoom::default().mobs_for(CharId(0), SpaceId::Dawnbreak);
    add_layers(&mut data, &patrols);
    serde_json::to_string(&data)
}

pub(in crate::auth_http) async fn dawnbreak() -> Result<impl IntoResponse, Failure> {
    // Decode the large terrain grids once, then serve the same immutable bytes.
    static META: OnceLock<serde_json::Result<String>> = OnceLock::new();
    let data = META
        .get_or_init(island_json)
        .as_ref()
        .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "invalid_zone_meta"))?;
    Ok(([(header::CONTENT_TYPE, "application/json")], data.as_str()))
}
