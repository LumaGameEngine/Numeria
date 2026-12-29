-- Glyph Atlas experiment: printable ASCII and decimal codepoints.
function on_init()
    numeria.log("Glyph Atlas example loaded")
end

function on_update(dt)
    local g = numeria.graphics
    g.clear(" ", 207, 211, 193, 14, 20, 29)
    g.text(2, 1, "NUMERIA / ASCII GLYPH ATLAS", 67, 214, 231)
    g.text(2, 3, "95 PRINTABLE CHARACTERS  /  DECIMAL CODEPOINTS", 148, 170, 198)

    for index = 0, 94 do
        local column = index % 13
        local row = math.floor(index / 13)
        local x, y = 1 + column * 4, 5 + row * 3
        local code = 32 + index
        local glyph = string.char(code)
        local fr, fg, fb, br, bg, bb = 183, 197, 179, 24, 34, 49
        if glyph == "@" then
            fr, fg, fb, br, bg, bb = 255, 183, 98, 66, 53, 42
        end
        g.cell(x, y, glyph, fr, fg, fb, br, bg, bb)
        local digits = string.format("%03d", code)
        g.text(x - 1, y + 1, digits, 148, 170, 198)
    end
    g.text(2, 32, "Switch presets to load each experiment's Lua example.", 128, 222, 202)
end
