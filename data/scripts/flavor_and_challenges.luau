--!strict
-- Mount flourishes, shrine bell rituals and optional combat objectives.
-- Rust checks ownership, cooldowns and eligibility, and pays any bonus.
return {
    emote = function(ctx)
        local golden = ctx.phase == "Dawn" or ctx.phase == "Sunset"
        if ctx.mount == "sky_drake" then
            -- Solar breath runs longest when the sun sits on the horizon.
            if golden then
                return { flourish = { motion = "solar_breath", beats = 4 } }
            end
            return { flourish = { motion = "solar_breath", beats = 2 } }
        elseif ctx.mount == "sun_strider" then
            if ctx.emote == "OverHere" or golden then
                return { flourish = { motion = "sun_strut", beats = 3 } }
            end
            return { flourish = { motion = "sun_strut", beats = 2 } }
        elseif ctx.mount == "reef_skimmer" then
            return { flourish = { motion = "mist_spray", beats = 2 } }
        end

        -- On foot, a plain wave stays a plain wave.
        if ctx.emote == "ClassGreeting" then
            if ctx.phase == "Twilight" or ctx.phase == "LanternNight" then
                return { flourish = { motion = "lantern_twirl", beats = 2 } }
            end
            return { flourish = { motion = "cloak_sweep", beats = 2 } }
        elseif ctx.emote == "Bow" then
            return { flourish = { motion = "cloak_sweep", beats = 1 } }
        end
        return "quiet"
    end,

    -- guild: 0 alone, 1 a pair, 2 a party, 3 a full guild. toll: strokes so far.
    shrine = function(ctx)
        if ctx.toll == 7 then
            return { ritual = { pattern = "cascade", tolls = 8, glow_pct = 70 + ctx.guild * 10 } }
        elseif ctx.guild >= 2 then
            return { ritual = { pattern = "round", tolls = 1 + ctx.toll, glow_pct = 40 + ctx.toll * 5 } }
        elseif ctx.guild == 1 then
            return { ritual = { pattern = "answer", tolls = 2, glow_pct = 30 + ctx.toll * 5 } }
        elseif ctx.phase == "Dawn" or ctx.phase == "LanternNight" then
            return { ritual = { pattern = "answer", tolls = 1, glow_pct = 25 } }
        end
        return "quiet"
    end,

    -- draw: a server roll from 0 to 11. Each family favors the skill that beats
    -- it. The last three rolls offer no objective, so it stays a treat.
    challenge = function(ctx)
        if ctx.draw >= 9 then
            return "quiet"
        end
        if ctx.family == "clockwork" then
            -- Armored fronts reward a rear strike.
            if ctx.draw < 5 then
                return { challenge = { pick = "Backstabber" } }
            elseif ctx.draw < 7 then
                return { challenge = { pick = "Blitz" } }
            end
            return { challenge = { pick = "ElementalFinisher" } }
        elseif ctx.family == "salt_reef" then
            -- Ranged skirmishers reward closing the distance.
            if ctx.draw < 5 then
                return { challenge = { pick = "Vanguard" } }
            elseif ctx.draw < 7 then
                return { challenge = { pick = "FirstBlood" } }
            end
            return { challenge = { pick = "Untouchable" } }
        elseif ctx.family == "briar_thorn" then
            if ctx.draw < 4 then
                return { challenge = { pick = "ElementalFinisher" } }
            elseif ctx.draw < 7 then
                return { challenge = { pick = "Untouchable" } }
            end
            return { challenge = { pick = "Vanguard" } }
        elseif ctx.family == "hollow" then
            if ctx.draw < 4 then
                return { challenge = { pick = "Untouchable" } }
            elseif ctx.draw < 7 then
                return { challenge = { pick = "ElementalFinisher" } }
            end
            return { challenge = { pick = "Backstabber" } }
        end
        -- Sun meadow packs are the gentlest place to learn speed.
        if ctx.zone == "dawnbreak" and ctx.draw < 5 then
            return { challenge = { pick = "FirstBlood" } }
        end
        return { challenge = { pick = "Blitz" } }
    end,
}
