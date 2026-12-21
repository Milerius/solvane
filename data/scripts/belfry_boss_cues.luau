--!strict
-- The encounter has already committed the phase and its mechanics.
return function(ctx)
    if ctx.to == 3 then
        return { taunt = "mob_bell_archon" }
    end
    return { taunt = "npc_ambient_bellkeeper" }
end
