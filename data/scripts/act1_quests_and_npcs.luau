--!strict
-- Act I direction: who greets how, what they nudge and how they play it.
-- Rust owns quest evidence, rewards and the localized words. A nudge that
-- contradicts the committed quest stage is refused.
return {
    -- stage: none, offered, active, ready or done, for this character's quest.
    -- rank: 0 below level 15, 1 below level 25, then 2.
    narrative = function(ctx)
        local raining = ctx.weather == "AlpineRain"
        local misty = ctx.weather == "MorningMist"
        local dark = ctx.phase == "Twilight" or ctx.phase == "LanternNight"

        -- A finished errand outranks the weather.
        if ctx.stage == "ready" then
            if ctx.npc == "smith" or ctx.npc == "drill_guide" then
                return { greeting = "gratitude", hint = "turn_in", acting_cues = { emotion = "proud", gesture = "hand_on_heart", head_tilt_deg = 0 } }
            elseif ctx.npc == "root_warden" then
                return { greeting = "gratitude", hint = "turn_in", acting_cues = { emotion = "proud", gesture = "bow", head_tilt_deg = 8, voice_clip_hint = "quest_q2_4_key" } }
            end
            return { greeting = "gratitude", hint = "turn_in", acting_cues = { emotion = "proud", gesture = "beckon", head_tilt_deg = 6 } }
        end

        -- Story openings carry their recorded line. New heroes on the mainland
        -- are told to gear up first.
        if ctx.stage == "offered" then
            if ctx.npc == "elder_bellkeeper" then
                return { greeting = "dawn_welcome", hint = "accept_offer", acting_cues = { emotion = "reverent", gesture = "ring_bell", head_tilt_deg = 5, voice_clip_hint = "quest_fc01_elder" } }
            elseif ctx.npc == "bellkeeper" then
                return { greeting = "day_welcome", hint = "accept_offer", acting_cues = { emotion = "worried", gesture = "point", head_tilt_deg = -8, voice_clip_hint = "quest_q1_1_map" } }
            elseif ctx.npc == "ferrymaster" then
                return { greeting = "day_welcome", hint = "accept_offer", acting_cues = { emotion = "playful", gesture = "beckon", head_tilt_deg = 10, voice_clip_hint = "quest_q2_1_board" } }
            elseif ctx.npc == "tide_cantor" then
                return { greeting = "mist_caution", hint = "accept_offer", acting_cues = { emotion = "reverent", gesture = "hand_on_heart", head_tilt_deg = 7, voice_clip_hint = "quest_q2_2_ask" } }
            elseif ctx.npc == "grove_archivist" then
                return { greeting = "day_welcome", hint = "accept_offer", acting_cues = { emotion = "warm", gesture = "point", head_tilt_deg = 4, voice_clip_hint = "quest_q2_3_spring" } }
            elseif ctx.npc == "root_warden" and ctx.rank == 0 then
                return { greeting = "mist_caution", hint = "prepare_gear", acting_cues = { emotion = "stern", gesture = "shrug", head_tilt_deg = -6, voice_clip_hint = "quest_q2_4_warn" } }
            elseif ctx.npc == "root_warden" then
                return { greeting = "mist_caution", hint = "accept_offer", acting_cues = { emotion = "stern", gesture = "beckon", head_tilt_deg = -4, voice_clip_hint = "quest_q2_4_warn" } }
            elseif ctx.npc == "crypt_keeper" and ctx.rank == 0 then
                return { greeting = "lantern_welcome", hint = "prepare_gear", acting_cues = { emotion = "worried", gesture = "point", head_tilt_deg = -10, voice_clip_hint = "greeting" } }
            end
            return { greeting = "day_welcome", hint = "accept_offer", acting_cues = { emotion = "warm", gesture = "beckon", head_tilt_deg = 5 } }
        end

        -- Mid-quest: the night and the storm make everyone fret.
        if ctx.stage == "active" then
            if raining then
                return { greeting = "rain_check", hint = "follow_objective", acting_cues = { emotion = "worried", gesture = "shield_eyes", head_tilt_deg = -12 } }
            elseif dark and ctx.rank == 0 then
                return { greeting = "lantern_welcome", hint = "prepare_gear", acting_cues = { emotion = "worried", gesture = "point", head_tilt_deg = -6 } }
            end
            return { greeting = "day_welcome", hint = "follow_objective", acting_cues = { emotion = "warm", gesture = "point", head_tilt_deg = 3 } }
        end

        -- The Elder sends finished heroes to the skiff.
        if ctx.stage == "done" and ctx.npc == "elder_bellkeeper" then
            return { greeting = "gratitude", hint = "seek_next_guide", acting_cues = { emotion = "proud", gesture = "bow", head_tilt_deg = 10, voice_clip_hint = "quest_fc05_elder" } }
        elseif ctx.stage == "done" and ctx.rank == 2 then
            return { greeting = "veteran_salute", hint = "seek_next_guide", acting_cues = { emotion = "proud", gesture = "bow", head_tilt_deg = 8 } }
        elseif ctx.stage == "done" then
            return { greeting = "gratitude", hint = "seek_next_guide", acting_cues = { emotion = "warm", gesture = "wave", head_tilt_deg = 4 } }
        end

        -- Small talk, read from the sky.
        if raining then
            return { greeting = "rain_check", acting_cues = { emotion = "weary", gesture = "shield_eyes", head_tilt_deg = -15 } }
        elseif misty and dark then
            return { greeting = "mist_caution", acting_cues = { emotion = "worried", gesture = "shrug", head_tilt_deg = -5 } }
        elseif ctx.phase == "LanternNight" and ctx.npc == "innkeeper" then
            return { greeting = "lantern_welcome", acting_cues = { emotion = "playful", gesture = "beckon", head_tilt_deg = 12 } }
        elseif dark then
            return { greeting = "lantern_welcome", acting_cues = { emotion = "weary", gesture = "wave", head_tilt_deg = 2 } }
        elseif ctx.phase == "Dawn" then
            return { greeting = "dawn_welcome", acting_cues = { emotion = "reverent", gesture = "bow", head_tilt_deg = 6 } }
        elseif ctx.phase == "Sunset" then
            return { greeting = "dusk_welcome", acting_cues = { emotion = "warm", gesture = "wave", head_tilt_deg = 4 } }
        elseif ctx.npc == "bellkeeper" or ctx.npc == "ferrymaster" or ctx.npc == "grove_archivist" or ctx.npc == "merchant" or ctx.npc == "tailor" or ctx.npc == "crypt_keeper" then
            return { greeting = "day_welcome", acting_cues = { emotion = "warm", gesture = "wave", head_tilt_deg = 5, voice_clip_hint = "greeting" } }
        end
        return { greeting = "day_welcome", acting_cues = { emotion = "warm", gesture = "wave", head_tilt_deg = 5 } }
    end,
}
