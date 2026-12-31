-- ReaperVI 3D Spatial Audio Bridge (`scripts/reaper_vi_audio.luau`)
-- Listens to `reaper_vi:audio` events from `ReaperVI.asi` and plays extracted ME3 LE
-- Reaper WAV files through VISE's XAudio2 3D spatial engine (distance rolloff + air low-pass).

local CLIPS: { [string]: string } = {
    horn_land = "reaper_vi_audio/horn_land.wav",
    stomp = "reaper_vi_audio/stomp.wav",
    beam_charge = "reaper_vi_audio/beam_charge.wav",
    beam_sweep = "reaper_vi_audio/beam_sweep.wav",
    servos = "reaper_vi_audio/servos.wav",
    har_laser_attack = "reaper_vi_audio/har_laser_attack.wav",
    har_laser_a = "reaper_vi_audio/har_laser_a.wav",
    har_laser_b = "reaper_vi_audio/har_laser_b.wav",
    -- The Destroyer's own (Rannoch): the roar it rises with, and its laser cover opening
    des_land = "reaper_vi_audio/des_land.wav",
    des_open = "reaper_vi_audio/des_open.wav",
    -- ... and being fought: the blast that brings it down, it getting up again, and its end (London)
    des_boom = "reaper_vi_audio/des_boom.wav",
    des_rise = "reaper_vi_audio/des_rise.wav",
    des_death = "reaper_vi_audio/des_death.wav",
    -- The capital ships' own: landing and firing on Earth, a Reaper taking off from London, and Sovereign
    -- flying away from Eden Prime (Mass Effect 1, not there if that game wasn't when this was set up)
    big_land = "reaper_vi_audio/big_land.wav",
    big_leave = "reaper_vi_audio/big_leave.wav",
    big_flyaway = "reaper_vi_audio/big_flyaway.wav",
    sov_fire = "reaper_vi_audio/sov_fire.wav",
    sov_laser_a = "reaper_vi_audio/sov_laser_a.wav",
    sov_laser_b = "reaper_vi_audio/sov_laser_b.wav",
    -- The military's, made by the setup (tools/build_military.py): a jet and a helicopter, moved along as they play, and
    -- a launch; a missile that hits, and a jet that comes past
    mil_jet = "reaper_vi_audio/mil_jet.wav",
    mil_heli = "reaper_vi_audio/mil_heli.wav",
    mil_launch = "reaper_vi_audio/mil_launch.wav",
    mil_boom = "reaper_vi_audio/mil_boom.wav",
    mil_flyby = "reaper_vi_audio/mil_flyby.wav",
}

-- These pick one of `<file>_1..n` at random, never the same one twice running: "horn" (hunting,
-- and the menu's horn button), Harbinger's growls and the Destroyer's sets. The landing has its own
-- clip, "horn_land" ("des_land" for the Destroyer).
local RANDOM_CLIPS: { [string]: { file: string, n: number, last: number } } = {
    horn = { file = "horn_hunt", n = 7, last = 0 },
    har_vox = { file = "har_vox", n = 7, last = 0 },
    -- The Destroyer's own: Rannoch's horns, calls, footfalls and servos, and Tuchanka's laser
    des_horn = { file = "des_horn", n = 3, last = 0 },
    des_call = { file = "des_call", n = 5, last = 0 },
    des_step = { file = "des_step", n = 5, last = 0 },
    des_servo = { file = "des_servo", n = 5, last = 0 },
    des_laser = { file = "des_laser", n = 4, last = 0 },
    des_hit = { file = "des_hit", n = 4, last = 0 },
    -- The capital ships' own: footfalls and servos, the ground tearing under a beam, and the voices of
    -- the Reapers on Earth
    big_step = { file = "big_step", n = 13, last = 0 },
    big_servo = { file = "big_servo", n = 14, last = 0 },
    big_rip = { file = "big_rip", n = 5, last = 0 },
    sov_vox = { file = "sov_vox", n = 9, last = 0 },
}

-- Calls that are logged each time they play; of any other clip, the first 8 each session
local LOGGED: { [string]: boolean } =
    { horn = true, horn_land = true, har_vox = true, sov_vox = true, des_horn = true, des_call = true, des_land = true, big_land = true, big_leave = true, big_flyaway = true, des_hit = true, des_boom = true, des_rise = true, des_death = true }
local other_logs = {}

local function pick_clip(name: string): string?
    local r = RANDOM_CLIPS[name]
    if r == nil then
        return CLIPS[name]
    end
    local i
    if r.last == 0 then
        i = math.random(1, r.n)
    else
        i = math.random(1, r.n - 1)
        if i >= r.last then
            i += 1
        end
    end
    r.last = i
    return string.format("reaper_vi_audio/%s_%d.wav", r.file, i)
end

-- Storm haze hold: while ReaperVI's storm is in, the timecycle values that hide distant things in it
-- are held down (VISE::_SET_TIMECYCLE_VAR_OVERRIDE, each tick from the game's own value), so the
-- Reapers can be seen from kilometres away. In ReaperVI's storm (AM_Thunder_Storm: the
-- CLOUDSCAPE_MIXED_HEAVY timecycle with the W_MOD_atmos_Hipr and W_MOD_precip_60_rain modifiers) the
-- fog density is already 0; the murk is the rain's fog (local_atmosphere_rain_fog_intensity and
-- local_atmosphere_rain_height_fog_intensity) and the heavy aerosol haze
-- (sky_scattering_aerosol_density_scale, up to 3.7 in the storm against about 1 in clear weather).
-- "fog_hold" gives the strengths; "fog_release" (sent once the storm starts to clear) fades the hold
-- out over `fade_s` alongside the clearing storm, then clears the overrides.
type HoldVar = { name: string, var: number, key: string, mode: string, missing: boolean, set: boolean }
local function hold_var(label: string, var_name: string, key: string, mode: string): HoldVar
    return { name = label, var = vise.joaat(var_name), key = key, mode = mode, missing = false, set = false }
end
local HOLD: { HoldVar } = {
    hold_var("rain fog", "local_atmosphere_rain_fog_intensity", "rain_keep", "scale"),
    hold_var("rain height fog", "local_atmosphere_rain_height_fog_intensity", "rain_keep", "scale"),
    hold_var("aerosol haze", "sky_scattering_aerosol_density_scale", "aerosol_max", "cap"),
    hold_var("fog", "local_atmosphere_fog_density", "density", "cap"),
}
local hold_params: { [string]: number }? = nil
local hold_t = 0.0 -- seconds since the hold began
local hold_log_at = 0.5 -- next time the values are logged (0.5, 10 and 30 s in)
local fade_t = 0.0
local fade_s = 0.0 -- > 0 while fading out

local function fog_clear()
    for _, h in ipairs(HOLD) do
        if h.set then
            pcall(vise.native.call, "VISE::_CLEAR_TIMECYCLE_VAR_OVERRIDE", "u32->b", h.var)
        end
        h.set = false
    end
    hold_params = nil
    fade_s = 0.0
end

local function smoothstep(x: number): number
    local t = math.clamp(x, 0.0, 1.0)
    return t * t * (3.0 - 2.0 * t)
end

local function fog_tick(dt: number)
    local params = hold_params
    if params == nil or not vise.native.available() then
        return
    end
    hold_t += dt
    local w = 1.0
    if fade_s > 0.0 then
        fade_t += dt
        w = 1.0 - smoothstep(fade_t / fade_s)
        if fade_t >= fade_s then
            fog_clear()
            vise.log("reaper_vi_audio: storm haze given back to the game")
            return
        end
    end
    local report: { string }? = nil
    if hold_t >= hold_log_at then
        report = {}
        hold_log_at = if hold_log_at < 1.0 then 10.0 elseif hold_log_at < 11.0 then 30.0 else math.huge
    end
    for _, h in ipairs(HOLD) do
        local v = params[h.key]
        if v ~= nil and not h.missing then
            local ok, game = pcall(vise.native.call, "VISE::_GET_TIMECYCLE_VAR", "u32->f32", h.var)
            if not ok or type(game) ~= "number" or game ~= game then
                h.missing = true
                vise.log("reaper_vi_audio: no " .. h.name .. " to hold (" .. tostring(game) .. ")")
            else
                local target = if h.mode == "cap" then math.min(game, v) else game * v
                local out = game + (target - game) * w
                local set_ok = pcall(vise.native.call, "VISE::_SET_TIMECYCLE_VAR_OVERRIDE", "u32,f32->b", h.var, out)
                h.set = h.set or set_ok
                if report ~= nil then
                    table.insert(report, string.format("%s %.5g -> %.5g", h.name, game, out))
                end
            end
        end
    end
    if report ~= nil then
        vise.log(string.format("reaper_vi_audio: storm haze %.0f s in: %s", hold_t, table.concat(report, ", ")))
    end
end

-- Cloud lift: every weather draws its volumetric cloud layer from 200 m to 1,500 m, so a 2 km Reaper
-- stands with its body in the cloud and only its legs show (2026-12-23 test, scratch `st\sheetB.jpg`).
-- While a Reaper is out, the plugin sends `cloud_lift` with the height the cloud base must clear (its
-- tallest Reaper plus a margin); the layer is raised to start there, keeping its thickness, and eased
-- back to the game's own values once none is left.
local CLOUD_BASE = vise.joaat("local_atmosphere_cloud_height")
local CLOUD_TOP = vise.joaat("local_atmosphere_cloud_height_top")
local LIFT_IN_S, LIFT_OUT_S = 6.0, 20.0
local lift_above = 0.0 -- the base the plugin asks for (m); 0 = no lift wanted
local lift_last = 0.0 -- the last base asked for, kept while it eases back
local lift_w = 0.0 -- 0..1, how far the lift is in
local lift_set = false
local lift_logged = false

local function lift_clear()
    if lift_set and vise.native.available() then
        pcall(vise.native.call, "VISE::_CLEAR_TIMECYCLE_VAR_OVERRIDE", "u32->b", CLOUD_BASE)
        pcall(vise.native.call, "VISE::_CLEAR_TIMECYCLE_VAR_OVERRIDE", "u32->b", CLOUD_TOP)
    end
    lift_set = false
end

local function lift_tick(dt: number)
    if lift_above > 0.0 then
        lift_w = math.min(1.0, lift_w + dt / LIFT_IN_S)
    elseif lift_w > 0.0 then
        lift_w = math.max(0.0, lift_w - dt / LIFT_OUT_S)
        if lift_w <= 0.0 then
            lift_clear()
            vise.log("reaper_vi_audio: cloud layer given back to the game")
            return
        end
    end
    if lift_w <= 0.0 or not vise.native.available() then
        return
    end
    local ok_b, gb = pcall(vise.native.call, "VISE::_GET_TIMECYCLE_VAR", "u32->f32", CLOUD_BASE)
    local ok_t, gt = pcall(vise.native.call, "VISE::_GET_TIMECYCLE_VAR", "u32->f32", CLOUD_TOP)
    if not ok_b or not ok_t or type(gb) ~= "number" or type(gt) ~= "number" or gb ~= gb or gt ~= gt then
        return
    end
    local base = math.max(gb, lift_last)
    local top = math.max(gt, base + math.max(gt - gb, 500.0))
    local k = smoothstep(lift_w)
    local ok1 = pcall(vise.native.call, "VISE::_SET_TIMECYCLE_VAR_OVERRIDE", "u32,f32->b", CLOUD_BASE, gb + (base - gb) * k)
    local ok2 = pcall(vise.native.call, "VISE::_SET_TIMECYCLE_VAR_OVERRIDE", "u32,f32->b", CLOUD_TOP, gt + (top - gt) * k)
    lift_set = lift_set or ok1 or ok2
    if not lift_logged and lift_w >= 1.0 then
        lift_logged = true
        vise.log(string.format("reaper_vi_audio: cloud layer %.0f-%.0f m lifted to %.0f-%.0f m", gb, gt, base, top))
    end
end

local active_ids: { number } = {}
-- Sounds that were given a name ("key"), so that they can be moved and stopped
local named: { [string]: number } = {}
local listener_pos: { number }? = nil
local fail_logs = 0

local function stop_all()
    if type(vise.audio) == "table" and type(vise.audio.stop) == "function" then
        for _, id in ipairs(active_ids) do
            pcall(vise.audio.stop, id)
        end
    end
    table.clear(active_ids)
    table.clear(named)
end

local function update_listener()
    if type(vise.audio) ~= "table" or type(vise.audio.listener) ~= "function" then
        return
    end
    -- The picture on the screen, whichever camera makes it: a free or a filming camera would otherwise hear what the
    -- player hears, wherever they stand
    local ok_c, cx, cy, cz = pcall(vise.native.call, "CAMERA::GET_FINAL_RENDERED_CAM_COORD", "->v3")
    local ok_r, _rx, _ry, rz = pcall(vise.native.call, "CAMERA::GET_FINAL_RENDERED_CAM_ROT", "i32->v3", 2)
    if not ok_c or type(cx) ~= "number" or (cx == 0 and cy == 0) then
        ok_c, cx, cy, cz = pcall(vise.native.call, "CAMERA::GET_GAMEPLAY_CAM_COORD", "->v3")
        ok_r, _rx, _ry, rz = pcall(vise.native.call, "CAMERA::GET_GAMEPLAY_CAM_ROT", "i32->v3", 2)
    end
    if not ok_c or type(cx) ~= "number" then
        return
    end
    local hdg = if ok_r and type(rz) == "number" then rz else 0.0
    pcall(vise.audio.listener, cx, cy, cz, hdg)
    listener_pos = { cx, cy, cz }
end

vise.events.on("reaper_vi:audio", function(payload: any)
    if type(payload) ~= "table" then
        return
    end
    if payload.cmd == "fog_hold" then
        local params: { [string]: number } = {}
        local d = tonumber(payload.density)
        if d ~= nil and d > 0 then
            params.density = d
        end
        local k = tonumber(payload.rain_keep)
        if k ~= nil and k >= 0 and k < 1 then
            params.rain_keep = k
        end
        local a = tonumber(payload.aerosol_max)
        if a ~= nil and a > 0 then
            params.aerosol_max = a
        end
        if next(params) ~= nil then
            if hold_params == nil or fade_s > 0.0 then
                hold_t = 0.0
                hold_log_at = 0.5
            end
            hold_params = params
            fade_s = 0.0
            vise.log(string.format("reaper_vi_audio: storm haze held (rain fog x%s, aerosol haze <= %s, fog <= %s)",
                tostring(params.rain_keep or "-"), tostring(params.aerosol_max or "-"), tostring(params.density or "-")))
        end
        return
    end
    if payload.cmd == "fog_release" then
        if hold_params ~= nil and fade_s <= 0.0 then
            fade_s = math.max(tonumber(payload.fade_s) or 8.0, 0.5)
            fade_t = 0.0
            vise.log(string.format("reaper_vi_audio: storm haze fading out over %.0f s", fade_s))
        end
        return
    end
    if payload.cmd == "cloud_lift" then
        local above = tonumber(payload.above_m) or 0.0
        if above > 0.0 then
            if above ~= lift_last then
                lift_logged = false
            end
            lift_last = above
            lift_above = above
        else
            lift_above = 0.0
        end
        vise.log(string.format("reaper_vi_audio: cloud lift %s", if above > 0.0 then string.format("to above %.0f m", above) else "released"))
        return
    end
    if payload.cmd == "stop_all" then
        stop_all()
        return
    end
    if payload.cmd == "move" or payload.cmd == "stop" then
        local key = tostring(payload.key or "")
        local id = named[key]
        if id ~= nil and type(vise.audio) == "table" then
            if payload.cmd == "move" then
                pcall(vise.audio.move, id, tonumber(payload.x) or 0, tonumber(payload.y) or 0, tonumber(payload.z) or 0)
            else
                pcall(vise.audio.stop, id)
                named[key] = nil
            end
        end
        return
    end
    if payload.cmd == "play" then
        local clip = pick_clip(tostring(payload.clip or ""))
        if clip == nil or type(vise.audio) ~= "table" or type(vise.audio.play_at) ~= "function" then
            return
        end
        update_listener()
        local x = tonumber(payload.x) or 0
        local y = tonumber(payload.y) or 0
        local z = tonumber(payload.z) or 0
        local near = tonumber(payload.near) or 150
        local far = tonumber(payload.far) or 1500
        local vol = tonumber(payload.vol) or 1.0
        local ok, id = pcall(vise.audio.play_at, clip, x, y, z, {
            volume = math.clamp(vol, 0.0, 4.0),
            near = math.max(1.0, near),
            far = math.max(near + 10.0, far),
        })
        -- Logs every horn and up to 20 failures, with the distance from the listener
        local dist = "?"
        if listener_pos ~= nil then
            local dx, dy, dz = x - listener_pos[1], y - listener_pos[2], z - listener_pos[3]
            dist = string.format("%.0f m", math.sqrt(dx * dx + dy * dy + dz * dz))
        end
        local played = ok and type(id) == "number" and id > 0
        if not played and fail_logs < 20 then
            fail_logs += 1
            vise.log(string.format("reaper_vi_audio: %s did not play (%s) at %s", tostring(payload.clip), tostring(id), dist))
        elseif played and (LOGGED[tostring(payload.clip)] or (other_logs[tostring(payload.clip)] or 0) < 8) then
            if not LOGGED[tostring(payload.clip)] then
                other_logs[tostring(payload.clip)] = (other_logs[tostring(payload.clip)] or 0) + 1
            end
            vise.log(string.format("reaper_vi_audio: %s id=%d at %s (near %.0f, far %.0f, vol %.2f)", clip, id, dist, near, far, vol))
        end
        if played then
            table.insert(active_ids, id)
            if payload.key ~= nil then
                named[tostring(payload.key)] = id
            end
            -- Prune finished voice IDs
            if #active_ids > 16 and type(vise.audio.playing) == "function" then
                local kept = {}
                for _, vid in ipairs(active_ids) do
                    local okp, alive = pcall(vise.audio.playing, vid)
                    if okp and alive == true then
                        table.insert(kept, vid)
                    end
                end
                active_ids = kept
            end
        end
    end
end)

vise.on_tick(function(dt: number)
    if #active_ids > 0 then
        update_listener()
    end
    fog_tick(dt)
    lift_tick(dt)
end)

vise.on_unload(function(_reason: string)
    stop_all()
    fog_clear()
    lift_clear()
end)

vise.log("reaper_vi_audio: spatial XAudio2 bridge ready")
