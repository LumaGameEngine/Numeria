-- A compact ASCII mask becomes a layered 2D sprite.
local x, y = 21, 11
local mask = table.concat({
    "....##....",
    "..######..",
    ".##....##.",
    "##..##..##",
    "##########",
    "..##..##..",
    "..##..##..",
    ".##....##.",
    "##......##",
}, "\n")

function on_update(dt, input)
    if input.left then x = math.max(2, x - 1) end
    if input.right then x = math.min(40, x + 1) end
    if input.up then y = math.max(5, y - 1) end
    if input.down then y = math.min(20, y + 1) end

    numeria.graphics.clear(" ", 221, 229, 225, 15, 22, 31)
    numeria.graphics.text(3, 2, "TEXT MASK -> 2D SPRITE", 92, 220, 205)
    numeria.graphics.text(3, 4, "MOVE WITH WASD", 151, 169, 194)
    numeria.graphics.sprite(x, y, mask, "#", 245, 185, 107)
    numeria.graphics.text(3, 29, "# = INK   . = TRANSPARENT", 151, 169, 194)
end
