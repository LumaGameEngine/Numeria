-- Dot Courier: a tiny character-cell adventure.
-- WASD moves, E talks to Mira, Enter advances a nearby interaction.
local W, H = 52, 33
local player = { x = 5, y = 5 }
local mira = { x = 46, y = 5 }
local dots = {}
local time, move_timer, quest_number = 0, 0, 1
local collected, requested = 0, 0
local quest_active = false
local message = "Find Mira and press E to ask for a delivery."
local near_mira = false

local function reset_dots()
    dots = {}
    local positions = {
        {8, 8}, {14, 6}, {24, 10}, {29, 7}, {37, 11},
        {9, 17}, {17, 20}, {25, 16}, {36, 21}, {42, 17},
        {7, 26}, {15, 28}, {24, 25}, {34, 28}, {43, 25},
        {12, 12}, {31, 13}, {39, 7}, {24, 10}, {5, 22}
    }
    for i, p in ipairs(positions) do
        dots[i] = { x = p[1], y = p[2], alive = true }
    end
end

local function blocked(x, y)
    if x < 1 or y < 1 or x >= W - 1 or y >= H - 1 then return true end
    -- Small buildings and a pond give the walkable field a bit of shape.
    if x >= 17 and x <= 22 and y >= 8 and y <= 12 then return true end
    if x >= 29 and x <= 34 and y >= 20 and y <= 24 then return true end
    if x >= 38 and x <= 42 and y >= 9 and y <= 12 then return true end
    return false
end

local function try_move(dx, dy)
    local nx, ny = player.x + dx, player.y + dy
    if not blocked(nx, ny) then
        player.x, player.y = nx, ny
        for _, dot in ipairs(dots) do
            if dot.alive and dot.x == nx and dot.y == ny then
                dot.alive = false
                collected = collected + 1
                message = "Dot collected: " .. collected .. " / " .. requested
                numeria.audio.play(880, 90, "sine", 24)
                break
            end
        end
    end
end

local function interact()
    if math.abs(player.x - mira.x) + math.abs(player.y - mira.y) > 1 then
        message = "Mira is too far away. Walk closer."
        return
    end
    if not quest_active then
        requested = 3 + ((quest_number - 1) % 4)
        collected = 0
        quest_active = true
        message = "Mira: Please bring me " .. requested .. " dots!"
        numeria.dialogue.show("Mira", "Collect " .. requested .. " glowing dots, then return to me.")
        numeria.audio.play(660, 140, "triangle", 28)
    elseif collected >= requested then
        message = "Mira: Lovely! Here is your next delivery request."
        numeria.dialogue.show("Mira", "Thank you! Now bring me " .. (3 + (quest_number % 4)) .. " dots.")
        quest_active = false
        quest_number = quest_number + 1
        reset_dots()
        collected = 0
        numeria.audio.play(990, 220, "square", 22)
    else
        message = "Mira: " .. collected .. " / " .. requested .. " dots so far."
        numeria.dialogue.show("Mira", "You have " .. collected .. " of " .. requested .. " dots. Keep looking!")
    end
end

function on_init()
    player = { x = 5, y = 5 }
    mira = { x = 46, y = 5 }
    time, move_timer, quest_number = 0, 0, 1
    collected, requested, quest_active = 0, 0, false
    message = "Find Mira and press E to ask for a delivery."
    reset_dots()
    numeria.log("Dot Courier adventure ready")
end

function on_update(dt, input)
    time = time + dt
    move_timer = move_timer + dt
    if move_timer >= 0.12 then
        move_timer = 0
        if input.left then try_move(-1, 0)
        elseif input.right then try_move(1, 0)
        elseif input.up then try_move(0, -1)
        elseif input.down then try_move(0, 1) end
    end

    near_mira = math.abs(player.x - mira.x) + math.abs(player.y - mira.y) <= 1
    if (input.interact or input.confirm) and near_mira then interact() end

    local g = numeria.graphics
    g.clear(".", 116, 132, 112, 30, 42, 39)
    g.rect(0, 0, W, H, "#", 189, 176, 139, 38, 47, 43)
    -- Paths, three small buildings, and the pond.
    g.fill_rect(2, 14, 48, 2, "=", 205, 190, 151, 93, 79, 60)
    g.fill_rect(24, 3, 2, 27, "=", 205, 190, 151, 93, 79, 60)
    g.fill_rect(17, 8, 6, 5, "#", 177, 142, 105, 79, 60, 48)
    g.fill_rect(29, 20, 6, 5, "~", 133, 190, 199, 48, 83, 94)
    g.fill_rect(38, 9, 5, 4, "#", 177, 142, 105, 79, 60, 48)

    -- Trees in fixed positions.
    for _, p in ipairs({{5,10},{11,6},{13,24},{8,28},{27,8},{36,17},{45,25},{47,12}}) do
        g.glyph(p[1], p[2], "T", 153, 183, 133)
    end
    for _, dot in ipairs(dots) do
        if dot.alive then g.glyph(dot.x, dot.y, "*", 244, 202, 111) end
    end
    g.glyph(mira.x, mira.y, "N", 123, 196, 193)
    g.glyph(player.x, player.y, "@", 246, 225, 183)

    g.fill_rect(1, 1, 50, 1, " ", 30, 42, 39, 30, 42, 39)
    g.text(2, 1, "DOT COURIER  /  MIRA'S DELIVERY", 241, 237, 220)
    local status = quest_active and ("DELIVERY: " .. collected .. " / " .. requested .. " DOTS") or "NO ACTIVE DELIVERY"
    g.text(2, 31, status, 123, 196, 193)
    g.text(29, 31, near_mira and "E / ENTER: TALK" or "WASD MOVE", 244, 190, 104)
    g.text(2, 29, message, 220, 220, 205)
end
