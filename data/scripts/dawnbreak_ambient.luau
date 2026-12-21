--!strict
-- Pick an existing localized resident line. No server state is writable.
return function(ctx)
    if ctx.crowd == 2 then
        return { bark = 1 }
    end
    return { bark = ctx.cycle % 3 }
end
