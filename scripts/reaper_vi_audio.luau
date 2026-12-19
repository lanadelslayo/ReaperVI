-- ReaperVI 3D Spatial Audio Bridge (`scripts/reaper_vi_audio.luau`)
-- Listens to `reaper_vi:audio` events from `ReaperVI.asi` and plays extracted ME3 LE
-- Reaper WAV files through VISE's XAudio2 3D spatial engine (distance rolloff + air low-pass).

local CLIPS: { [string]: string } = {
    horn = "reaper_vi_audio/horn.wav",
    stomp = "reaper_vi_audio/stomp.wav",
    beam_charge = "reaper_vi_audio/beam_charge.wav",
    beam_sweep = "reaper_vi_audio/beam_sweep.wav",
    servos = "reaper_vi_audio/servos.wav",
}

local active_ids: { number } = {}

local function stop_all()
    if type(vise.audio) == "table" and type(vise.audio.stop) == "function" then
        for _, id in ipairs(active_ids) do
            pcall(vise.audio.stop, id)
        end
    end
    table.clear(active_ids)
end

local function update_listener()
    if type(vise.audio) ~= "table" or type(vise.audio.listener) ~= "function" then
        return
    end
    local ok_c, cx, cy, cz = pcall(vise.native.call, "CAMERA::GET_GAMEPLAY_CAM_COORD", "->v3")
    if not ok_c or type(cx) ~= "number" then
        return
    end
    local ok_r, _rx, _ry, rz = pcall(vise.native.call, "CAMERA::GET_GAMEPLAY_CAM_ROT", "i32->v3", 2)
    local hdg = if ok_r and type(rz) == "number" then rz else 0.0
    pcall(vise.audio.listener, cx, cy, cz, hdg)
end

vise.events.on("reaper_vi:audio", function(payload: any)
    if type(payload) ~= "table" then
        return
    end
    if payload.cmd == "stop_all" then
        stop_all()
        return
    end
    if payload.cmd == "play" then
        local clip = CLIPS[tostring(payload.clip or "")]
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
        if ok and type(id) == "number" and id > 0 then
            table.insert(active_ids, id)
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

vise.on_tick(function(_dt: number)
    if #active_ids > 0 then
        update_listener()
    end
end)

vise.on_unload(function(_reason: string)
    stop_all()
end)

vise.log("reaper_vi_audio: spatial XAudio2 bridge ready")
