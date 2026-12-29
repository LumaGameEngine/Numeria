-- Scripted contour overlay for the native coupled-wave field.
local W, H = 52, 33
local time = 0

function on_init()
    time = 0
    numeria.log("Wave Simulation Lua overlay loaded")
end

function on_update(dt)
    time = time + dt
    local g = numeria.graphics
    g.text(2, 1, "WAVE LAB / COUPLED FIELDS", 67, 214, 231)
    for x = 2, W - 3 do
        local phase = x * 0.2 + time * 1.4
        local y1 = 16 + math.floor(math.sin(phase) * 7)
        local y2 = 16 + math.floor(math.sin(phase * 0.7 + 1.1) * 5)
        g.glyph(x, y1, "~", 123, 196, 193)
        if x % 2 == 0 then
            g.glyph(x, y2, ".", 244, 190, 104)
        end
    end
    g.text(2, H - 2, "NATIVE FIELD + TWO LUA WAVEFRONTS", 148, 170, 198)
end
