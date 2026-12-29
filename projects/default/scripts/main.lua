local VIEW_X, VIEW_Y, VIEW_W, VIEW_H = 2, 2, 48, 28

local player = { x = 10, y = 14, radius = 8, msg = nil }
local props = {
    { x = 18, y = 10, ch = "T", r = 244, g = 190, b = 104, label = "TERMINAL: signal locked" },
    { x = 34, y = 19, ch = "C", r = 123, g = 196, b = 193, label = "CRATE: +1 spare cell" },
    { x = 26, y = 8,  ch = "B", r = 235, g = 120, b = 95,  label = "BEACON: pulse online" }
}

local walls = {}
local lit_grid = {}

local function is_wall(x, y)
    if x < VIEW_X or x >= VIEW_X + VIEW_W or y < VIEW_Y or y >= VIEW_Y + VIEW_H then
        return true
    end
    if x == VIEW_X or x == VIEW_X + VIEW_W - 1 or y == VIEW_Y or y == VIEW_Y + VIEW_H - 1 then
        return true
    end
    if y == 15 and x >= 14 and x <= 21 then return true end
    if x == 28 and y >= 7  and y <= 12 then return true end
    if y == 14 and x >= 31 and x <= 39 then return true end
    if x == 15 and y >= 18 and y <= 23 then return true end
    return false
end

-- Cast 36 rays outward from player instead of testing every grid cell
local function recompute_light()
    for y = VIEW_Y, VIEW_Y + VIEW_H - 1 do
        lit_grid[y] = {}
    end

    local rays = 36
    local step_size = 0.5
    for i = 0, rays - 1 do
        local ang = (i / rays) * math.pi * 2
        local dx = math.cos(ang) * step_size
        local dy = math.sin(ang) * step_size
        local rx, ry = player.x + 0.5, player.y + 0.5
        local steps = math.floor(player.radius / step_size)

        for _ = 1, steps do
            rx = rx + dx
            ry = ry + dy
            local gx, gy = math.floor(rx), math.floor(ry)
            lit_grid[gy] = lit_grid[gy] or {}
            lit_grid[gy][gx] = true
            if is_wall(gx, gy) then
                break
            end
        end
    end
end

local function step_demo_input()
    local tx = 25 + math.floor(math.cos(time * 0.7) * 14)
    local ty = 16 + math.floor(math.sin(time * 1.1) * 7)
    local nx, ny = player.x, player.y
    if tx > player.x then nx = player.x + 1 elseif tx < player.x then nx = player.x - 1 end
    if not is_wall(nx, player.y) then
        player.x = nx
        return true
    end
    if ty > player.y then ny = player.y + 1 elseif ty < player.y then ny = player.y - 1 end
    if not is_wall(player.x, ny) then
        player.y = ny
        return true
    end
    return false
end

function on_init()
    numeria.log("Light lantern script loaded")
    time = 0
    move_acc = 0
    recompute_light()
end

function on_update(dt)
    time = time + dt
    move_acc = move_acc + dt
    local g = numeria.graphics

    if move_acc >= 0.09 then
        move_acc = 0
        if step_demo_input() then
            recompute_light()
        end
    end

    local near = nil
    for i = 1, #props do
        local p = props[i]
        if math.abs(p.x - player.x) + math.abs(p.y - player.y) <= 2 then
            near = p
            break
        end
    end
    if near and math.floor(time * 2) % 6 == 0 then
        player.msg = near.label
    elseif not near then
        player.msg = nil
    end

    g.clear(" ", 180, 185, 180, 10, 13, 16)
    g.rect(VIEW_X, VIEW_Y, VIEW_W, VIEW_H, "+", 55, 68, 74, 10, 13, 16)

    -- Only draw lit cells instead of all 1,344 cells
    for y = VIEW_Y + 1, VIEW_Y + VIEW_H - 2 do
        local row = lit_grid[y]
        if row then
            for x = VIEW_X + 1, VIEW_X + VIEW_W - 2 do
                if row[x] then
                    local d = math.abs(x - player.x) + math.abs(y - player.y)
                    if is_wall(x, y) then
                        g.glyph(x, y, "#", 225, 210, 180)
                    elseif d <= 5 then
                        g.glyph(x, y, ":", 225, 175, 95)
                    else
                        g.glyph(x, y, ".", 120, 105, 80)
                    end
                end
            end
        end
    end

    for i = 1, #props do
        local p = props[i]
        if lit_grid[p.y] and lit_grid[p.y][p.x] then
            g.glyph(p.x, p.y, p.ch, p.r, p.g, p.b)
        end
    end

    g.glyph(player.x, player.y, "@", 255, 245, 190)
    g.text(5, 3, "LIGHT LANTERN (BUDGET SAFE)", 244, 190, 104)
    if player.msg then
        g.text(5, 28, player.msg, 123, 196, 193)
    elseif near then
        g.text(5, 28, "[E] INSPECT " .. near.ch, 244, 190, 104)
    else
        g.text(5, 28, string.format("POS: %d,%d   T: %.1fs", player.x, player.y, time), 177, 191, 193)
    end
end
