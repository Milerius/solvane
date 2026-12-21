mod limits;

use super::*;
use crate::luau_host::{tests::source, vm};
use serde_json::json;
use std::time::Duration;

const AMPLE: Duration = Duration::from_secs(10);

/// What the installed module says, as plain JSON.
fn answer(input: Input) -> Value {
    let script = input.hook().0;
    let code = vm::compile(source(script), script, &script.contexts()).unwrap();
    let (proposal, _) = vm::execute(&code, input, AMPLE).unwrap();
    let tagged = serde_json::to_value(proposal).unwrap();
    tagged
        .as_object()
        .and_then(|domain| domain.values().next().cloned())
        .unwrap_or(tagged)
}

/// `{input} => {json}` rows, so each case reads like the event it describes.
fn rows(table: &str) -> impl Iterator<Item = (Input, Value)> {
    table.lines().filter(|l| !l.is_empty()).map(|line| {
        let (input, value) = line.split_once(" => ").expect(line);
        (
            serde_json::from_str(input).expect(line),
            serde_json::from_str(value).expect(line),
        )
    })
}

fn installed_scripts_answer(table: &str) {
    for (input, expected) in rows(table) {
        assert_eq!(answer(input), expected, "{input:?}");
    }
}

#[test]
fn ambient_events_follow_the_sky_the_zone_and_the_crowd() {
    installed_scripts_answer(
        r#"
{"World":{"zone":"dawnbreak","phase":"LanternNight","weather":"MorningMist","crowd":2,"beat":2}} => {"lantern_wisps":{"mood":"ambush","wisps":4}}
{"World":{"zone":"dawnbreak","phase":"LanternNight","weather":"SunlitBreeze","crowd":2,"beat":2}} => {"lantern_wisps":{"mood":"drift","wisps":3}}
{"World":{"zone":"dawnbreak","phase":"LanternNight","weather":"MorningMist","crowd":0,"beat":2}} => "quiet"
{"World":{"zone":"dawnbreak","phase":"Dawn","weather":"SunlitBreeze","crowd":3,"beat":1}} => {"dawn_chime":{"chimes":5,"blessing_minutes":5}}
{"World":{"zone":"solmere","phase":"Dawn","weather":"SunlitBreeze","crowd":1,"beat":7}} => {"dawn_chime":{"chimes":1,"blessing_minutes":2}}
{"World":{"zone":"aethelwood","phase":"Noon","weather":"AlpineRain","crowd":1,"beat":0}} => {"rain_shelter":{"haven":"canopy_hall","urgency":2}}
{"World":{"zone":"solmere","phase":"Noon","weather":"AlpineRain","crowd":1,"beat":4}} => {"rain_shelter":{"haven":"tide_abbey","urgency":3}}
{"World":{"zone":"dawnbreak","phase":"Noon","weather":"AlpineRain","crowd":1,"beat":8}} => {"rain_shelter":{"haven":"cloister","urgency":1}}
{"World":{"zone":"dawnbreak","phase":"Twilight","weather":"AlpineRain","crowd":1,"beat":0}} => {"rain_shelter":{"haven":"inn","urgency":2}}
{"World":{"zone":"valdoria","phase":"Noon","weather":"SunlitBreeze","crowd":2,"beat":7}} => {"archmonster":{"family":"clockwork"}}
{"World":{"zone":"valdoria","phase":"Noon","weather":"SunlitBreeze","crowd":1,"beat":7}} => "quiet"
{"World":{"zone":"solmere","phase":"Noon","weather":"PetalGusts","crowd":1,"beat":10}} => {"harvest_bloom":{"resource":"tide_pearl","nodes":2}}
{"World":{"zone":"valdoria","phase":"Morning","weather":"SunlitBreeze","crowd":1,"beat":11}} => "quiet"
"#,
    );
}

#[test]
fn live_facts_are_quantized_into_the_rehearsed_domain() {
    let contexts = Script::Ambient.contexts();
    let world = |peers, tick| {
        let input = Input::world(Zone::Solmere, Phase::Noon, Weather::AlpineRain, peers, tick);
        assert!(contexts.contains(&input), "{input:?}");
        (
            input.fields()["crowd"].as_u64(),
            input.fields()["beat"].as_u64(),
        )
    };
    for (peers, crowd) in [
        (0, 0),
        (1, 1),
        (4, 1),
        (5, 2),
        (31, 2),
        (32, 3),
        (usize::MAX, 3),
    ] {
        assert_eq!(world(peers, 0).0, Some(crowd));
    }
    for (tick, beat) in [
        (0, 0),
        (99, 0),
        (100, 1),
        (1199, 11),
        (1200, 0),
        (u64::MAX, 0),
    ] {
        let expected = if tick == u64::MAX {
            tick / 100 % 12
        } else {
            beat
        };
        assert_eq!(world(1, tick).1, Some(expected));
    }
    let contexts = Script::Quests.contexts();
    for (level, rank) in [(0, 0), (14, 0), (15, 1), (24, 1), (25, 2), (u16::MAX, 2)] {
        let input = Input::npc(
            Npc::Smith,
            Stage::Done,
            Weather::AlpineRain,
            Phase::Dawn,
            level,
        );
        assert!(contexts.contains(&input));
        assert_eq!(input.fields()["rank"], json!(rank));
    }
}

#[test]
fn boss_cues_cover_three_phases_every_pillar_and_the_crypt() {
    installed_scripts_answer(
        r#"
{"Belfry":{"from":1,"to":2}} => "Bellkeeper"
{"Belfry":{"from":2,"to":3}} => "Archon"
{"Archon":{"moment":"door","phase":1,"bell":"west","party":4}} => {"fanfare":{"motif":"ascend","swell":1}}
{"Archon":{"moment":"engage","phase":1,"bell":"west","party":1}} => {"chime_shield":{"rings":1,"telegraph_ticks":21}}
{"Archon":{"moment":"pulse","phase":1,"bell":"west","party":4}} => {"chime_shield":{"rings":4,"telegraph_ticks":12}}
{"Archon":{"moment":"phase","phase":2,"bell":"west","party":1}} => {"bell_pillars":{"order":["west","east","north","south"],"interval_ticks":9}}
{"Archon":{"moment":"phase","phase":2,"bell":"east","party":1}} => {"bell_pillars":{"order":["east","west","south","north"],"interval_ticks":9}}
{"Archon":{"moment":"phase","phase":2,"bell":"north","party":2}} => {"bell_pillars":{"order":["north","south","west","east"],"interval_ticks":8}}
{"Archon":{"moment":"phase","phase":2,"bell":"south","party":4}} => {"bell_pillars":{"order":["south","north","east","west"],"interval_ticks":6}}
{"Archon":{"moment":"phase","phase":3,"bell":"east","party":2}} => {"enrage":{"tempo_pct":140,"tremor":3}}
{"Archon":{"moment":"pulse","phase":3,"bell":"east","party":2}} => {"enrage":{"tempo_pct":125,"tremor":1}}
{"Crypt":{"moment":"door","room":3,"turn":0,"party":1}} => {"fanfare":{"motif":"toll","swell":3}}
{"Crypt":{"moment":"engage","room":1,"turn":0,"party":1}} => {"crypt_dialogue":{"line":"watch_the_floor"}}
{"Crypt":{"moment":"engage","room":2,"turn":0,"party":2}} => {"crypt_dialogue":{"line":"keep_together"}}
{"Crypt":{"moment":"engage","room":3,"turn":0,"party":2}} => {"crypt_dialogue":{"line":"latchback_stirs"}}
{"Crypt":{"moment":"pulse","room":1,"turn":1,"party":2}} => {"crypt_trap":{"tell":"dust_fall","lead_ticks":14}}
{"Crypt":{"moment":"pulse","room":3,"turn":1,"party":2}} => {"crypt_trap":{"tell":"chain_rattle","lead_ticks":12}}
{"Crypt":{"moment":"phase","room":1,"turn":1,"party":2}} => "quiet"
"#,
    );
}

#[test]
fn narratives_match_the_committed_stage_the_weather_and_the_hero() {
    installed_scripts_answer(
        r#"
{"Npc":{"npc":"elder_bellkeeper","stage":"offered","weather":"SunlitBreeze","phase":"Dawn","rank":0}} => {"greeting":"dawn_welcome","hint":"accept_offer","acting_cues":{"emotion":"reverent","gesture":"ring_bell","head_tilt_deg":5,"voice_clip_hint":"quest_fc01_elder"}}
{"Npc":{"npc":"root_warden","stage":"offered","weather":"SunlitBreeze","phase":"Noon","rank":0}} => {"greeting":"mist_caution","hint":"prepare_gear","acting_cues":{"emotion":"stern","gesture":"shrug","head_tilt_deg":-6,"voice_clip_hint":"quest_q2_4_warn"}}
{"Npc":{"npc":"root_warden","stage":"offered","weather":"SunlitBreeze","phase":"Noon","rank":1}} => {"greeting":"mist_caution","hint":"accept_offer","acting_cues":{"emotion":"stern","gesture":"beckon","head_tilt_deg":-4,"voice_clip_hint":"quest_q2_4_warn"}}
{"Npc":{"npc":"miller","stage":"active","weather":"AlpineRain","phase":"Noon","rank":0}} => {"greeting":"rain_check","hint":"follow_objective","acting_cues":{"emotion":"worried","gesture":"shield_eyes","head_tilt_deg":-12,"voice_clip_hint":null}}
{"Npc":{"npc":"smith","stage":"ready","weather":"AlpineRain","phase":"Noon","rank":0}} => {"greeting":"gratitude","hint":"turn_in","acting_cues":{"emotion":"proud","gesture":"hand_on_heart","head_tilt_deg":0,"voice_clip_hint":null}}
{"Npc":{"npc":"merchant","stage":"done","weather":"SunlitBreeze","phase":"Noon","rank":2}} => {"greeting":"veteran_salute","hint":"seek_next_guide","acting_cues":{"emotion":"proud","gesture":"bow","head_tilt_deg":8,"voice_clip_hint":null}}
{"Npc":{"npc":"merchant","stage":"none","weather":"SunlitBreeze","phase":"Noon","rank":0}} => {"greeting":"day_welcome","hint":null,"acting_cues":{"emotion":"warm","gesture":"wave","head_tilt_deg":5,"voice_clip_hint":"greeting"}}
{"Npc":{"npc":"innkeeper","stage":"none","weather":"SunlitBreeze","phase":"LanternNight","rank":0}} => {"greeting":"lantern_welcome","hint":null,"acting_cues":{"emotion":"playful","gesture":"beckon","head_tilt_deg":12,"voice_clip_hint":null}}
"#,
    );
}

#[test]
fn flavor_covers_each_mount_the_shrine_and_weighted_objectives() {
    installed_scripts_answer(
        r#"
{"Emote":{"mount":"sky_drake","emote":"Wave","phase":"Sunset"}} => {"flourish":{"motion":"solar_breath","beats":4}}
{"Emote":{"mount":"sky_drake","emote":"Wave","phase":"Noon"}} => {"flourish":{"motion":"solar_breath","beats":2}}
{"Emote":{"mount":"sun_strider","emote":"OverHere","phase":"Noon"}} => {"flourish":{"motion":"sun_strut","beats":3}}
{"Emote":{"mount":"reef_skimmer","emote":"Bow","phase":"Noon"}} => {"flourish":{"motion":"mist_spray","beats":2}}
{"Emote":{"mount":"on_foot","emote":"ClassGreeting","phase":"LanternNight"}} => {"flourish":{"motion":"lantern_twirl","beats":2}}
{"Emote":{"mount":"on_foot","emote":"Wave","phase":"Noon"}} => "quiet"
{"Shrine":{"phase":"Noon","guild":0,"toll":0}} => "quiet"
{"Shrine":{"phase":"Noon","guild":2,"toll":3}} => {"ritual":{"pattern":"round","tolls":4,"glow_pct":55}}
{"Shrine":{"phase":"Noon","guild":3,"toll":7}} => {"ritual":{"pattern":"cascade","tolls":8,"glow_pct":100}}
"#,
    );
    let weights = |zone, family| {
        let mut counts = std::collections::BTreeMap::<String, u8>::new();
        for draw in 0..12 {
            let pick = answer(Input::Challenge { zone, family, draw });
            let name = pick["challenge"]["pick"].as_str().unwrap_or("quiet");
            *counts.entry(name.to_owned()).or_default() += 1;
        }
        serde_json::to_value(counts).unwrap()
    };
    assert_eq!(
        weights(Zone::Valdoria, Family::Clockwork),
        json!({"Backstabber":5,"Blitz":2,"ElementalFinisher":2,"quiet":3})
    );
    assert_eq!(
        weights(Zone::Solmere, Family::SaltReef),
        json!({"Vanguard":5,"FirstBlood":2,"Untouchable":2,"quiet":3})
    );
    assert_eq!(
        weights(Zone::Dawnbreak, Family::SunMeadow),
        json!({"FirstBlood":5,"Blitz":4,"quiet":3})
    );
}
