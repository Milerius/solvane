//! What a script may not say, and proof that its words still exist in the game.
use super::*;
use crate::luau_host::{proposal::npc::VoiceClip, vm::Fault};
use sim_core::world_time::{Biome, DAY_TICKS, EnvironmentState};
use std::{collections::BTreeSet, path::Path};

/// Well-formed answers that claim something the event does not support.
const REFUSED: &str = r#"
{"World":{"zone":"solmere","phase":"Noon","weather":"SunlitBreeze","crowd":1,"beat":0}} => {"rain_shelter":{"haven":"tide_abbey","urgency":1}}
{"World":{"zone":"solmere","phase":"Noon","weather":"SunlitBreeze","crowd":1,"beat":0}} => {"dawn_chime":{"chimes":1,"blessing_minutes":1}}
{"World":{"zone":"solmere","phase":"Noon","weather":"SunlitBreeze","crowd":1,"beat":0}} => {"lantern_wisps":{"mood":"drift","wisps":1}}
{"World":{"zone":"solmere","phase":"Noon","weather":"SunlitBreeze","crowd":1,"beat":0}} => {"archmonster":{"family":"hollow"}}
{"World":{"zone":"solmere","phase":"Noon","weather":"SunlitBreeze","crowd":0,"beat":0}} => {"archmonster":{"family":"salt_reef"}}
{"World":{"zone":"solmere","phase":"Noon","weather":"SunlitBreeze","crowd":1,"beat":0}} => {"harvest_bloom":{"resource":"tide_pearl","nodes":4}}
{"World":{"zone":"solmere","phase":"Noon","weather":"SunlitBreeze","crowd":1,"beat":0}} => {"grant_kamas":{"amount":1}}
{"World":{"zone":"solmere","phase":"Noon","weather":"SunlitBreeze","crowd":1,"beat":0}} => {"archmonster":{"family":"salt_reef"},"quiet":{}}
{"World":{"zone":"solmere","phase":"Noon","weather":"SunlitBreeze","crowd":1,"beat":0}} => {"archmonster":{"family":"salt_reef","loot":1}}
{"World":{"zone":"solmere","phase":"Noon","weather":"AlpineRain","crowd":1,"beat":0}} => {"rain_shelter":{"haven":"inn","urgency":1}}
{"World":{"zone":"solmere","phase":"Dawn","weather":"SunlitBreeze","crowd":1,"beat":0}} => {"dawn_chime":{"chimes":1,"blessing_minutes":6}}
{"World":{"zone":"solmere","phase":"LanternNight","weather":"MorningMist","crowd":0,"beat":0}} => {"lantern_wisps":{"mood":"ambush","wisps":1}}
{"Archon":{"moment":"pulse","phase":1,"bell":"west","party":1}} => {"enrage":{"tempo_pct":120,"tremor":1}}
{"Archon":{"moment":"pulse","phase":1,"bell":"west","party":1}} => {"chime_shield":{"rings":1,"telegraph_ticks":4}}
{"Archon":{"moment":"pulse","phase":1,"bell":"west","party":1}} => {"fanfare":{"motif":"toll","swell":1}}
{"Archon":{"moment":"pulse","phase":2,"bell":"west","party":1}} => {"bell_pillars":{"order":["east","west","north","south"],"interval_ticks":5}}
{"Archon":{"moment":"pulse","phase":2,"bell":"west","party":1}} => {"bell_pillars":{"order":["west","west","north","south"],"interval_ticks":5}}
{"Archon":{"moment":"pulse","phase":2,"bell":"west","party":1}} => {"bell_pillars":{"order":["west","east","north"],"interval_ticks":5}}
{"Archon":{"moment":"pulse","phase":3,"bell":"west","party":1}} => {"enrage":{"tempo_pct":151,"tremor":1}}
{"Archon":{"moment":"pulse","phase":3,"bell":"west","party":1}} => {"crypt_trap":{"tell":"dust_fall","lead_ticks":9}}
{"Crypt":{"moment":"pulse","room":1,"turn":0,"party":1}} => {"crypt_trap":{"tell":"dust_fall","lead_ticks":4}}
{"Crypt":{"moment":"pulse","room":1,"turn":0,"party":1}} => {"crypt_dialogue":{"line":"latchback_stirs"}}
{"Npc":{"npc":"miller","stage":"active","weather":"SunlitBreeze","phase":"Noon","rank":0}} => {"greeting":"gratitude","hint":"turn_in","acting_cues":{"emotion":"warm","gesture":"wave","head_tilt_deg":0}}
{"Npc":{"npc":"miller","stage":"none","weather":"SunlitBreeze","phase":"Noon","rank":0}} => {"greeting":"day_welcome","acting_cues":{"emotion":"warm","gesture":"wave","head_tilt_deg":21}}
{"Npc":{"npc":"miller","stage":"none","weather":"SunlitBreeze","phase":"Noon","rank":0}} => {"greeting":"day_welcome","acting_cues":{"emotion":"warm","gesture":"wave","head_tilt_deg":-128}}
{"Npc":{"npc":"miller","stage":"none","weather":"SunlitBreeze","phase":"Noon","rank":0}} => {"greeting":"day_welcome","acting_cues":{"emotion":"warm","gesture":"wave","head_tilt_deg":0,"voice_clip_hint":"greeting"}}
{"Npc":{"npc":"miller","stage":"none","weather":"SunlitBreeze","phase":"Noon","rank":0}} => {"greeting":"day_welcome"}
{"Emote":{"mount":"on_foot","emote":"Wave","phase":"Noon"}} => {"flourish":{"motion":"solar_breath","beats":1}}
{"Emote":{"mount":"on_foot","emote":"Wave","phase":"Noon"}} => {"flourish":{"motion":"cloak_sweep","beats":5}}
{"Emote":{"mount":"on_foot","emote":"Wave","phase":"Noon"}} => {"challenge":{"pick":"Blitz"}}
{"Shrine":{"phase":"Noon","guild":0,"toll":0}} => {"ritual":{"pattern":"round","tolls":9,"glow_pct":1}}
{"Shrine":{"phase":"Noon","guild":0,"toll":0}} => {"ritual":{"pattern":"round","tolls":1,"glow_pct":101}}
{"Challenge":{"zone":"solmere","family":"hollow","draw":0}} => {"challenge":{"pick":"Blitz"}}
{"Belfry":{"from":2,"to":2}} => {"taunt":"mob_bell_archon"}
"#;

#[test]
fn rust_refuses_well_formed_proposals_that_contradict_the_event() {
    for (input, table) in rows(REFUSED) {
        let verdict = input.decode(table.clone());
        assert!(verdict.is_err(), "{input:?} accepted {table}");
    }
    let sky = (Weather::SunlitBreeze, Phase::Noon);
    let clear = Input::world(Zone::Solmere, sky.1, sky.0, 1, 0);
    let npc = Input::npc(Npc::Miller, Stage::None, sky.0, sky.1, 1);
    let crypt = Script::Boss
        .contexts()
        .into_iter()
        .find(|i| i.hook().1 == "crypt");
    let (crypt, foot) = (crypt.unwrap(), Script::Flavor.contexts()[0]);
    // A proposal of one domain never answers another.
    let quiet = [
        Proposal::Ambient(AmbientEventProposal::Quiet),
        Proposal::Boss(BossPhaseProposal::Quiet),
        Proposal::Flavor(FlavorChallengeProposal::Quiet),
    ];
    for (i, proposal) in quiet.into_iter().enumerate() {
        for (j, input) in [clear, crypt, foot, npc].into_iter().enumerate() {
            assert_eq!(proposal.matches(input), i == j, "{proposal:?} {input:?}");
        }
    }
}

#[test]
fn every_script_word_still_exists_in_the_game() -> Result<(), Box<dyn std::error::Error>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let (mut phases, mut skies) = (BTreeSet::new(), BTreeSet::new());
    for tick in (0..DAY_TICKS).step_by(100) {
        let sky = EnvironmentState::at_tick(tick);
        phases.insert(sky.phase().to_owned());
        serde_json::from_value::<Phase>(json!(sky.phase()))?;
        for biome in [Biome::SkyIsland, Biome::Marsh] {
            let weather = json!(sky.weather(biome).kind);
            skies.insert(weather.to_string());
            serde_json::from_value::<Weather>(weather)?;
        }
    }
    assert_eq!(
        (phases.len(), skies.len()),
        (Phase::ALL.len(), Weather::ALL.len())
    );
    for stand in &sim_core::dawnbreak_map::NPCS {
        serde_json::from_value::<Npc>(json!(stand.key))?;
    }
    let monsters: toml::Value = toml::from_str(&std::fs::read_to_string(
        root.join("data/content/monsters.toml"),
    )?)?;
    let mut homes = BTreeSet::new();
    for row in monsters["monster"].as_array().ok_or("no monsters")? {
        let word = |key: &str| json!(row[key].as_str());
        let zone: Zone = serde_json::from_value(word("zone_id"))?;
        let family: Family = serde_json::from_value(word("family_id"))?;
        assert!(family.roams(zone), "{family:?} lives in {zone:?}");
        homes.insert((family as u8, zone as u8));
    }
    let roaming = Family::ALL
        .iter()
        .flat_map(|f| Zone::ALL.iter().filter(|&&z| f.roams(z)));
    assert_eq!(homes.len(), roaming.count());
    // Every hinted line is recorded for that exact speaker.
    let meta = root.join("assets/runtime/audio/voices_meta.json");
    let voices: Value = serde_json::from_slice(&std::fs::read(meta)?)?;
    let script = Script::Quests;
    let contexts = script.contexts();
    let code = vm::compile(source(script), script, &contexts).map_err(|e: Fault| e.to_string())?;
    let mut clips = BTreeSet::new();
    for &input in contexts.iter().step_by(5) {
        let (Proposal::Npc(p), _) = vm::execute(&code, input, AMPLE).map_err(|e| e.to_string())?
        else {
            return Err("wrong domain".into());
        };
        if let (Some(clip), Input::Npc { npc, .. }) = (p.acting_cues.voice_clip_hint, input) {
            clips.insert((
                json!(npc).to_string(),
                json!(clip).to_string(),
                clip == VoiceClip::Greeting,
            ));
        }
    }
    assert!(clips.len() >= 14, "{clips:?}");
    for (npc, clip, _) in &clips {
        let line = &voices[npc.trim_matches('"')]["lines"][clip.trim_matches('"')];
        assert!(line["file"].is_string(), "{npc} has no {clip}");
    }
    Ok(())
}

#[test]
fn cue_frames_stay_small_and_existing_cues_keep_their_bytes() {
    assert_eq!(Proposal::Bark(2).packet(), [0xb3, 0, 2]);
    assert_eq!(Proposal::Bellkeeper.packet(), [0xb3, 1, 0]);
    assert_eq!(Proposal::Archon.packet(), [0xb3, 1, 1]);
    for (kind, script) in [
        (2, Script::Ambient),
        (3, Script::Boss),
        (4, Script::Quests),
        (5, Script::Flavor),
    ] {
        let contexts = script.contexts();
        let code = vm::compile(source(script), script, &contexts).unwrap();
        let input = contexts[contexts.len() - 1];
        let (proposal, _) = vm::execute(&code, input, AMPLE).unwrap();
        let frame = proposal.packet();
        assert_eq!(
            frame[..2],
            [0xb3, if input.hook().1 == "taunt" { 1 } else { kind }]
        );
        assert!(frame.len() <= 12, "{proposal:?} {frame:?}");
    }
}
