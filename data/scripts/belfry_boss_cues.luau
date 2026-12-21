--!strict
-- Staging for the Bell-Archon and the Silent Crypt. The encounter has already
-- committed the phase, the exposed pillar, the hazard tiles and all damage.
return {
    -- The line spoken when a phase changes.
    taunt = function(ctx)
        if ctx.to == 3 then
            return { taunt = "mob_bell_archon" }
        end
        return { taunt = "npc_ambient_bellkeeper" }
    end,

    -- moment: door, engage, phase or pulse. party: 1 to 4 heroes.
    archon = function(ctx)
        if ctx.moment == "door" then
            return { fanfare = { motif = "ascend", swell = ctx.phase } }
        end

        -- Phase 1, Chime Shield. Smaller parties get a longer telegraph.
        if ctx.phase == 1 then
            if ctx.moment == "phase" then
                return "quiet"
            end
            return { chime_shield = { rings = ctx.party, telegraph_ticks = 24 - ctx.party * 3 } }
        end

        -- Phase 2, Resonant Pillars. The first light is always the pillar that
        -- Rust exposed. The rest cross the room so the sweep stays readable.
        if ctx.phase == 2 then
            local pace = 10 - ctx.party
            if ctx.bell == "west" then
                return { bell_pillars = { order = { "west", "east", "north", "south" }, interval_ticks = pace } }
            elseif ctx.bell == "east" then
                return { bell_pillars = { order = { "east", "west", "south", "north" }, interval_ticks = pace } }
            elseif ctx.bell == "north" then
                return { bell_pillars = { order = { "north", "south", "west", "east" }, interval_ticks = pace } }
            end
            return { bell_pillars = { order = { "south", "north", "east", "west" }, interval_ticks = pace } }
        end

        -- Phase 3, the last peal. The transition hits hardest.
        if ctx.moment == "phase" then
            return { enrage = { tempo_pct = 140, tremor = 3 } }
        end
        return { enrage = { tempo_pct = 125, tremor = 1 } }
    end,

    -- turn: the board turn modulo four, so repeated tells can alternate.
    crypt = function(ctx)
        if ctx.moment == "door" then
            if ctx.room == 3 then
                return { fanfare = { motif = "toll", swell = 3 } }
            end
            return { fanfare = { motif = "hush", swell = ctx.room } }
        end
        if ctx.moment == "engage" then
            if ctx.room == 3 then
                return { crypt_dialogue = { line = "latchback_stirs" } }
            elseif ctx.room == 2 and ctx.party > 1 then
                return { crypt_dialogue = { line = "keep_together" } }
            end
            return { crypt_dialogue = { line = "watch_the_floor" } }
        end
        if ctx.moment == "pulse" then
            if ctx.room == 3 then
                return { crypt_trap = { tell = "chain_rattle", lead_ticks = 12 } }
            elseif ctx.turn % 2 == 0 then
                return { crypt_trap = { tell = "stripe_glow", lead_ticks = 16 } }
            end
            return { crypt_trap = { tell = "dust_fall", lead_ticks = 14 } }
        end
        return "quiet"
    end,
}
