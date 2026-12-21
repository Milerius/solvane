--!strict
-- World events for Dawnbreak and the mainland. A script suggests, Rust decides.
-- Rust owns the sky, spawns, buffs and cooldowns, and refuses any event that
-- does not suit the real zone, phase, weather or crowd.
return {
    -- Pick an existing localized resident line.
    bark = function(ctx)
        if ctx.crowd == 2 then
            return { bark = 1 }
        end
        return { bark = ctx.cycle % 3 }
    end,

    -- crowd: 0 empty, 1 a party, 2 a busy square, 3 a festival.
    -- beat: twelve ten-second steps. Most of them stay quiet on purpose.
    world_event = function(ctx)
        if ctx.crowd == 0 then
            return "quiet"
        end

        -- A storm outranks everything else. It returns every 40 seconds.
        if ctx.weather == "AlpineRain" and ctx.beat % 4 == 0 then
            local dark = ctx.phase == "Twilight" or ctx.phase == "LanternNight"
            if ctx.zone == "valdoria" then
                return { rain_shelter = { haven = "guild_shrine", urgency = 2 } }
            elseif ctx.zone == "solmere" then
                return { rain_shelter = { haven = "tide_abbey", urgency = 3 } }
            elseif ctx.zone == "aethelwood" then
                return { rain_shelter = { haven = "canopy_hall", urgency = 2 } }
            elseif dark then
                return { rain_shelter = { haven = "inn", urgency = 2 } }
            end
            return { rain_shelter = { haven = "cloister", urgency = 1 } }
        end

        -- Golden hour: the sanctuary bells answer the sunrise.
        if ctx.phase == "Dawn" and ctx.beat % 6 == 1 then
            if ctx.zone == "dawnbreak" then
                return { dawn_chime = { chimes = 2 + ctx.crowd, blessing_minutes = 5 } }
            end
            return { dawn_chime = { chimes = ctx.crowd, blessing_minutes = 2 } }
        end

        -- Lantern Night: wisps drift at dusk and hunt in the mist.
        if ctx.phase == "LanternNight" and ctx.beat % 3 == 2 then
            if ctx.weather == "MorningMist" then
                return { lantern_wisps = { mood = "ambush", wisps = 2 + ctx.crowd } }
            end
            return { lantern_wisps = { mood = "drift", wisps = 3 } }
        elseif ctx.phase == "Twilight" and ctx.beat == 2 then
            return { lantern_wisps = { mood = "drift", wisps = 1 } }
        end

        -- Rare pops: one beat in each two-minute cycle.
        if ctx.beat == 7 and ctx.crowd >= 2 then
            if ctx.zone == "dawnbreak" and ctx.phase == "LanternNight" then
                return { archmonster = { family = "hollow" } }
            elseif ctx.zone == "dawnbreak" then
                return { archmonster = { family = "sun_meadow" } }
            elseif ctx.zone == "valdoria" then
                return { archmonster = { family = "clockwork" } }
            elseif ctx.zone == "solmere" then
                return { archmonster = { family = "salt_reef" } }
            end
            return { archmonster = { family = "briar_thorn" } }
        end
        if ctx.beat == 10 and ctx.weather == "PetalGusts" then
            if ctx.zone == "solmere" then
                return { harvest_bloom = { resource = "tide_pearl", nodes = 2 } }
            elseif ctx.zone == "aethelwood" then
                return { harvest_bloom = { resource = "amber_shard", nodes = 2 } }
            end
            return { harvest_bloom = { resource = "ley_herb", nodes = ctx.crowd } }
        end

        return "quiet"
    end,
}
