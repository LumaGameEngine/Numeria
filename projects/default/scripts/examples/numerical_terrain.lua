-- Lua contour overlay for the native numerical height field.
local W, H = 52, 33
local time = 0

function on_init()
    time = 0
    numeria.log("Numerical Terrain Lua overlay loaded")
end

function on_update(dt)
    time = time + dt
    local g = numeria.graphics
    g.text(2, 1, "NUMERICAL TERRAIN / LUA CONTOURS", 67, 214, 231)
    for x = 2, W - 3, 2 do
        local y = 15 + math.floor(math.sin(x * 0.18 + time * 0.7) * 7)
        if y > 2 and y < H - 2 then
            g.glyph(x, y, "*", 255, 183, 98)
        end
    end
    g.text(2, H - 2, "DIGIT HEIGHT FIELD + SCRIPTED CONTOUR", 148, 170, 198)
end
