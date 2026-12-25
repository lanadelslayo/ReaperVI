"""Resolve named ME3 LE Reaper WwiseEvents and WwiseStreams to clean PCM WAV files."""
import argparse
import array
import os
import struct
import subprocess
import sys
import wave

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from extract_me3_audio import DEFAULT_ME3_ROOT, DEFAULT_OUT_DIR, DEFAULT_VGMSTREAM, decompress_pcc, parse_names  # noqa: E402


def fnv1_32(s: str) -> int:
    h = 0x811C9DC5
    for b in s.lower().encode("ascii"):
        h = ((h * 0x01000193) & 0xFFFFFFFF) ^ b
    return h


def parse_exports(data: bytes):
    names, exp_count, exp_off, imp_count, imp_off = parse_names(data)
    # Build import name lookup (negative indices)
    imp_names = {}
    p = imp_off
    for i in range(imp_count):
        # classPkg(8), className(8), link(4), objName(8) = 28 bytes
        _, _, _, name_idx, _ = struct.unpack_from("<QQiII", data, p)
        imp_names[-(i + 1)] = names[name_idx] if 0 <= name_idx < len(names) else f"imp_{i}"
        p += 28
    exports = []
    p = exp_off
    for i in range(exp_count):
        cls_idx, sup_idx, link, name_idx, name_num, arch, obj_flags, serial_sz, serial_off = struct.unpack_from(
            "<iiiiiiQII", data, p
        )
        p += 40
        # exportFlags(4), netCount(4) + netCount*4, guid(16), pkgFlags(4)
        exp_flags, net_cnt = struct.unpack_from("<II", data, p)
        p += 8 + net_cnt * 4 + 20
        cls_name = imp_names.get(cls_idx, str(cls_idx))
        obj_name = names[name_idx] if 0 <= name_idx < len(names) else f"exp_{i}"
        exports.append((i + 1, cls_name, obj_name, serial_off, serial_sz))
    return names, exports


def extract_wwise_streams(pcc_name: str, filter_substrs, me3_root: str = DEFAULT_ME3_ROOT):
    cooked = os.path.join(me3_root, "BioGame", "CookedPCConsole")
    data = decompress_pcc(os.path.join(cooked, pcc_name), me3_root=me3_root)
    names, exports = parse_exports(data)
    found = []
    for idx, cls_name, obj_name, off, sz in exports:
        if cls_name != "WwiseStream":
            continue
        low = obj_name.lower()
        if filter_substrs and not any(k in low for k in filter_substrs):
            continue
        blob = data[off:off + sz]
        # Find Filename NameProperty in UObject properties, then binary tail:
        # Tail of ME3 WwiseStream after None (8 bytes): unk(4), dataSize(4), dataOffset(4) ...
        # Let's locate AFC name among names referenced in blob and parse tail!
        afc_name = None
        for pos in range(0, len(blob) - 8, 4):
            ni = struct.unpack_from("<I", blob, pos)[0]
            if 0 <= ni < len(names) and ("wwise_" in names[ni].lower() or "cinedes" in names[ni].lower()):
                if os.path.exists(os.path.join(cooked, names[ni] + ".afc")):
                    afc_name = names[ni] + ".afc"
                    break
        # Find None property index
        none_idx = names.index("None") if "None" in names else -1
        none_pos = -1
        for pos in range(4, len(blob) - 16, 4):
            if struct.unpack_from("<II", blob, pos) == (none_idx, 0):
                none_pos = pos + 8
                break
        if afc_name and none_pos > 0 and none_pos + 16 <= len(blob):
            # ME3 LE WwiseStream tail: flags(4), elemCount/size(4), dataSize(4), dataOffset(4)
            u0, u1, u2, u3 = struct.unpack_from("<4I", blob, none_pos)
            afc_path = os.path.join(cooked, afc_name)
            afc_len = os.path.getsize(afc_path)
            # Check which pair is (size, offset) pointing to RIFF
            with open(afc_path, "rb") as af:
                for sz_cand, off_cand in [(u1, u2), (u2, u3), (u1, u3)]:
                    if 0 <= off_cand < afc_len and 100 <= sz_cand <= afc_len - off_cand:
                        af.seek(off_cand)
                        riff = af.read(8)
                        # (Its own length as well: another sound can start at the wrong candidate)
                        if riff[:4] == b"RIFF" and struct.unpack_from("<I", riff, 4)[0] + 8 == sz_cand:
                            found.append((obj_name, afc_name, off_cand, sz_cand))
                            break
    return data, names, exports, found


def map_hirc_events(data: bytes, event_names: list[str]):
    """Parse all HIRC chunks in decompressed PCC and map event names -> embedded WEM IDs."""
    # Parse banks
    banks = []
    idx = 0
    while True:
        at = data.find(b"BKHD", idx)
        if at < 0:
            break
        bsz = struct.unpack_from("<I", data, at + 4)[0]
        if 8 <= bsz <= 256:
            p = at + 8 + bsz
            didx, data_off, hirc = {}, None, None
            while p + 8 <= len(data):
                cid = data[p:p + 4]
                csz = struct.unpack_from("<I", data, p + 4)[0]
                if not all(32 <= b < 127 for b in cid) or csz > len(data) - p:
                    break
                if cid == b"DIDX":
                    for i in range(0, csz, 12):
                        wid, woff, wsz = struct.unpack_from("<3I", data, p + 8 + i)
                        didx[wid] = (woff, wsz)
                elif cid == b"DATA":
                    data_off = p + 8
                elif cid == b"HIRC":
                    hirc = data[p + 8:p + 8 + csz]
                    break
                p += 8 + csz
            if hirc:
                banks.append((didx, data_off, hirc))
        idx = at + 4

    target_hashes = {fnv1_32(e): e for e in event_names}
    results = {}
    for bi, (didx, data_off, hirc) in enumerate(banks):
        cnt = struct.unpack_from("<I", hirc, 0)[0]
        p = 4
        objs = {}  # id -> (otype, body)
        for _ in range(cnt):
            if p + 5 > len(hirc):
                break
            otype = hirc[p]
            osz = struct.unpack_from("<I", hirc, p + 1)[0]
            oid = struct.unpack_from("<I", hirc, p + 5)[0]
            body = hirc[p + 9:p + 5 + osz]
            objs[oid] = (otype, body)
            p += 5 + osz
        # Build quick graph: any u32 inside an object body referencing another oid or a didx WEM id
        def collect_wems(root_id, depth=0, seen=None):
            if seen is None:
                seen = set()
            if root_id in seen or depth > 6:
                return set()
            seen.add(root_id)
            out = set()
            if root_id in didx:
                out.add(root_id)
            if root_id not in objs:
                return out
            otype, body = objs[root_id]
            # Scan 4-byte aligned and 1-byte aligned u32s for child oids or WEM ids
            for off in range(0, len(body) - 3):
                val = struct.unpack_from("<I", body, off)[0]
                if val in didx:
                    out.add(val)
                elif val in objs and val != root_id:
                    out |= collect_wems(val, depth + 1, seen)
            return out

        for h, ename in target_hashes.items():
            if h in objs:
                wems = sorted(collect_wems(h))
                if wems:
                    results[ename] = (bi, data_off, {w: didx[w] for w in wems})
    return results


def decode_to_wav(wem_bytes: bytes, out_wav: str, vgmstream_exe: str = DEFAULT_VGMSTREAM) -> float:
    tmp_wem = out_wav + ".wem"
    with open(tmp_wem, "wb") as f:
        f.write(wem_bytes)
    try:
        subprocess.run([vgmstream_exe, "-o", out_wav, tmp_wem], capture_output=True, check=True)
    finally:
        if os.path.exists(tmp_wem):
            os.remove(tmp_wem)
    with wave.open(out_wav) as w:
        return w.getnframes() / w.getframerate()


# ReaperVI's spatial WAV clips and their exact sources in the ME3 LE packages
REAPER_AUDIO_PACK = [
    # Reaper horns (2026-12-20, chosen by the user): London's first horn for the landing, and seven
    # takes from Tuchanka, London and the Earth prologue that the audio script picks from at random
    # while hunting. Event entries name the exact WEM the event's sound plays (traced event ->
    # action -> sound; the decoded length matches the event's DurationSeconds).
    ("horn_land.wav",   "BioP_Cat002.pcc", "event",  "Play_env_cat002_reaper_horn_01",       164148507),
    ("horn_hunt_1.wav", "BioP_Kro002.pcc", "stream", "env_kro002_reaper_horn_01_wav",        None),
    ("horn_hunt_2.wav", "BioP_Kro002.pcc", "stream", "env_kro002_reaper_horn_02_wav",        None),
    ("horn_hunt_3.wav", "BioP_Kro002.pcc", "stream", "env_kro002_reaper_horn_03_wav",        None),
    ("horn_hunt_4.wav", "BioP_Cat002.pcc", "event",  "Play_env_cat002_reaper_horn_02",       816936894),
    ("horn_hunt_5.wav", "BioP_Cat002.pcc", "event",  "Play_env_cat002_reaper_horn_03",       90867293),
    ("horn_hunt_6.wav", "BioP_ProEar.pcc", "event",  "Play_lvlevnt_proear_reaper_walk_horn", 204759911),
    ("horn_hunt_7.wav", "BioP_ProEar.pcc", "event",  "Play_lvlevnt_proear_reaper_walk_horn", 611019075),
    ("stomp.wav",       "BioD_Gth002_220ReaperAwakes.pcc", "event",  "Play_cinedes_gth002_reaper_emerge_footstep_02", 412097578),
    ("beam_charge.wav", "BioD_Gth002_220ReaperAwakes.pcc", "stream", "cinedes_gth002_reaper_eye_on_wav",           None),
    ("beam_sweep.wav",  "BioD_Cat002_080Reapers.pcc",      "stream", "env_cat002_reaper_gunships_wav",             None),
    ("servos.wav",      "BioD_Cat002_080Reapers.pcc",      "stream", "env_cat002_reaper_walk_servos_wav",          None),
    # Harbinger's own, from the final run to the beam. The laser is an attack plus two tracks that play
    # together. Its voice event picks one clip at random: these growls, or the London horns above.
    ("har_laser_attack.wav", "BioP_End001.pcc", "event", "Play_env_end001_harbinger_laser_attack", 255968132),
    ("har_laser_a.wav", "BioP_End001.pcc",         "event",  "Play_env_end001_harbinger_laser",              48630944),
    ("har_laser_b.wav", "BioP_End001.pcc",         "event",  "Play_env_end001_harbinger_laser",              98318085),
    ("har_vox_1.wav",   "BioP_End001.pcc",         "event",  "Play_env_end001_harbinger_vox",                431180365),
    ("har_vox_2.wav",   "BioP_End001.pcc",         "event",  "Play_env_end001_harbinger_vox",                220935111),
    ("har_vox_3.wav",   "BioP_End001.pcc",         "event",  "Play_env_end001_harbinger_vox",                401619543),
    ("har_vox_4.wav",   "BioP_End001.pcc",         "event",  "Play_env_end001_harbinger_vox",                568778536),
    ("har_vox_5.wav",   "BioP_End001.pcc",         "event",  "Play_env_end001_harbinger_vox",                550004540),
    ("har_vox_6.wav",   "BioP_End001.pcc",         "event",  "Play_env_end001_harbinger_vox",                244439588),
    ("har_vox_7.wav",   "BioP_End001.pcc",         "event",  "Play_env_end001_harbinger_vox",                307973193),
    # The Destroyer's own sounds (2026-12-24), from its Rannoch fight (the sound banks are in the level's
    # persistent file) and, for the shot it fires on the move, Tuchanka's Destroyer laser. Its charged shot
    # plays har_laser_*: ME3 uses those recordings for Rannoch's stationary laser as well.
    ("des_land.wav",    "BioD_Gth002_220ReaperAwakes.pcc", "event", "Play_cinedes_gth002_reaper_reveal_roar", 1053518555),
    ("des_open.wav",    "BioP_Gth002.pcc", "event", "Play_env_gth002_reaper_open_laser_cover", 877824250),
    ("des_horn_1.wav",   "BioP_Gth002.pcc", "event", "Play_env_gth002_reaper_horn", 236332166),
    ("des_horn_2.wav",   "BioP_Gth002.pcc", "event", "Play_env_gth002_reaper_horn", 142894962),
    ("des_horn_3.wav",   "BioP_Gth002.pcc", "event", "Play_env_gth002_reaper_horn", 173354133),
    ("des_call_1.wav",   "BioP_Gth002.pcc", "event", "Play_env_gth002_reaper_call", 476174757),
    ("des_call_2.wav",   "BioP_Gth002.pcc", "event", "Play_env_gth002_reaper_call", 2150914),
    ("des_call_3.wav",   "BioP_Gth002.pcc", "event", "Play_env_gth002_reaper_call", 401303419),
    ("des_call_4.wav",   "BioP_Gth002.pcc", "event", "Play_env_gth002_reaper_call", 537226770),
    ("des_call_5.wav",   "BioP_Gth002.pcc", "event", "Play_env_gth002_reaper_call", 7102052),
    ("des_step_1.wav",   "BioP_Gth002.pcc", "event", "Play_gth002_reaper_foot_fall", 471382665),
    ("des_step_2.wav",   "BioP_Gth002.pcc", "event", "Play_gth002_reaper_foot_fall", 540346523),
    ("des_step_3.wav",   "BioP_Gth002.pcc", "event", "Play_gth002_reaper_foot_fall", 493183922),
    ("des_step_4.wav",   "BioP_Gth002.pcc", "event", "Play_gth002_reaper_foot_fall", 249653667),
    ("des_step_5.wav",   "BioP_Gth002.pcc", "event", "Play_gth002_reaper_foot_fall", 60483276),
    ("des_servo_1.wav",  "BioP_Gth002.pcc", "event", "Play_env_gth002_reaper_servo_down", 855927543),
    ("des_servo_2.wav",  "BioP_Gth002.pcc", "event", "Play_env_gth002_reaper_servo_down", 672106880),
    ("des_servo_3.wav",  "BioP_Gth002.pcc", "event", "Play_env_gth002_reaper_servo_down", 778581982),
    ("des_servo_4.wav",  "BioP_Gth002.pcc", "event", "Play_env_gth002_reaper_servo_down", 967731596),
    ("des_servo_5.wav",  "BioP_Gth002.pcc", "event", "Play_env_gth002_reaper_servo_down", 418291116),
    ("des_laser_1.wav",  "BioP_Kro002.pcc", "event", "Play_env_kro001_reaper_lsr_01", 185840444),
    ("des_laser_2.wav",  "BioP_Kro002.pcc", "event", "Play_env_kro001_reaper_lsr_01", 545157185),
    ("des_laser_3.wav",  "BioP_Kro002.pcc", "event", "Play_env_kro001_reaper_lsr_01", 508198487),
    ("des_laser_4.wav",  "BioP_Kro002.pcc", "event", "Play_env_kro001_reaper_lsr_01", 71743692),
    # The capital ships' own (2026-12-24): the Reapers of the Earth prologue (landing, footfalls, servos,
    # voices, laser), Thessia's footfalls, and Harbinger's servos, the ground tearing under its laser, and
    # a Reaper taking off, from London. A sixth value cuts the clip to that many seconds.
    ("big_land.wav", "BioP_ProEar.pcc", "stream", "lvlevnt_proear_reaperland_wav", None),
    ("big_step_1.wav", "BioP_ProEar.pcc", "event", "Play_lvlevnt_proear_reaper_walk_foot", 532337782),
    ("big_step_2.wav", "BioP_ProEar.pcc", "event", "Play_lvlevnt_proear_reaper_walk_foot", 495888325),
    ("big_step_3.wav", "BioP_ProEar.pcc", "event", "Play_lvlevnt_proear_reaper_walk_foot", 491018456),
    ("big_step_4.wav", "BioP_Cat002.pcc", "event", "Play_env_cat002_reaper_walk_foot_fall", 1029543096),
    ("big_step_5.wav", "BioP_Cat002.pcc", "event", "Play_env_cat002_reaper_walk_foot_fall", 431138341),
    ("big_step_6.wav", "BioP_Cat002.pcc", "event", "Play_env_cat002_reaper_walk_foot_fall", 638105224),
    ("big_step_7.wav", "BioP_Cat002.pcc", "event", "Play_env_cat002_reaper_walk_foot_fall", 329306667),
    ("big_step_8.wav", "BioP_Cat002.pcc", "event", "Play_env_cat002_reaper_walk_foot_fall", 498602194),
    ("big_step_9.wav", "BioP_Cat002.pcc", "event", "Play_env_cat002_reaper_walk_foot_fall", 274788258),
    ("big_step_10.wav", "BioP_Cat002.pcc", "event", "Play_env_cat002_reaper_walk_foot_fall", 914953753),
    ("big_step_11.wav", "BioP_Cat002.pcc", "event", "Play_env_cat002_reaper_walk_foot_fall", 273859709),
    ("big_step_12.wav", "BioP_Cat002.pcc", "event", "Play_env_cat002_reaper_walk_foot_fall", 1018791357),
    ("big_step_13.wav", "BioP_Cat002.pcc", "event", "Play_env_cat002_reaper_walk_foot_fall", 711408506),
    ("big_servo_1.wav", "BioP_ProEar.pcc", "event", "Play_lvlevnt_proear_reaper_walk_servo", 917655207),
    ("big_servo_2.wav", "BioP_ProEar.pcc", "event", "Play_lvlevnt_proear_reaper_walk_servo", 746508795),
    ("big_servo_3.wav", "BioP_ProEar.pcc", "event", "Play_lvlevnt_proear_reaper_walk_servo", 284271841),
    ("big_servo_4.wav", "BioP_ProEar.pcc", "event", "Play_lvlevnt_proear_reaper_walk_servo", 682977376),
    ("big_servo_5.wav", "BioP_End001.pcc", "event", "Play_env_end001_harbinger_servo_up", 631214440),
    ("big_servo_6.wav", "BioP_End001.pcc", "event", "Play_env_end001_harbinger_servo_up", 669369106),
    ("big_servo_7.wav", "BioP_End001.pcc", "event", "Play_env_end001_harbinger_servo_up", 318184108),
    ("big_servo_8.wav", "BioP_End001.pcc", "event", "Play_env_end001_harbinger_servo_up", 40347617),
    ("big_servo_9.wav", "BioP_End001.pcc", "event", "Play_env_end001_harbinger_servo_up", 949713085),
    ("big_servo_10.wav", "BioP_End001.pcc", "event", "Play_env_end001_harbinger_servo_down", 448432983),
    ("big_servo_11.wav", "BioP_End001.pcc", "event", "Play_env_end001_harbinger_servo_down", 66475357),
    ("big_servo_12.wav", "BioP_End001.pcc", "event", "Play_env_end001_harbinger_servo_down", 248223735),
    ("big_servo_13.wav", "BioP_End001.pcc", "event", "Play_env_end001_harbinger_servo_down", 650030881),
    ("big_servo_14.wav", "BioP_End001.pcc", "event", "Play_env_end001_harbinger_servo_down", 275514699),
    ("big_rip_1.wav", "BioP_End001.pcc", "event", "Play_env_end001_harbinger_damage", 614974142),
    ("big_rip_2.wav", "BioP_End001.pcc", "event", "Play_env_end001_harbinger_damage", 717017004),
    ("big_rip_3.wav", "BioP_End001.pcc", "event", "Play_env_end001_harbinger_damage", 35697920),
    ("big_rip_4.wav", "BioP_End001.pcc", "event", "Play_env_end001_harbinger_damage", 275641901),
    ("big_rip_5.wav", "BioP_End001.pcc", "event", "Play_env_end001_harbinger_damage", 62857442),
    ("big_leave.wav", "BioP_End001.pcc", "stream", "env_end001_conduit_run_reaper_leave_wav", None),
    ("sov_vox_1.wav", "BioP_ProEar.pcc", "event", "Play_lvlevnt_proear_reaper_walk_vox", 938913605),
    ("sov_vox_2.wav", "BioP_ProEar.pcc", "event", "Play_lvlevnt_proear_reaper_walk_vox", 83248599),
    ("sov_vox_3.wav", "BioP_ProEar.pcc", "event", "Play_lvlevnt_proear_reaper_walk_vox", 757120333),
    ("sov_vox_4.wav", "BioP_ProEar.pcc", "event", "Play_lvlevnt_proear_reaper_walk_vox", 173176019),
    ("sov_vox_5.wav", "BioP_ProEar.pcc", "event", "Play_lvlevnt_proear_reaper_walk_vox", 1064824320),
    ("sov_vox_6.wav", "BioP_ProEar.pcc", "event", "Play_lvlevnt_proear_reaper_walk_vox", 739932673),
    ("sov_vox_7.wav", "BioP_ProEar.pcc", "event", "Play_lvlevnt_proear_reaper_walk_vox", 556478518),
    ("sov_vox_8.wav", "BioP_ProEar.pcc", "event", "Play_lvlevnt_proear_reaper_walk_vox", 354875929),
    ("sov_vox_9.wav", "BioP_ProEar.pcc", "event", "Play_lvlevnt_proear_reaper_walk_vox", 917054704),
    ("sov_fire.wav", "BioP_ProEar.pcc", "event", "Play_lvlevnt_proear_reaper_fire", 780008378),
    # (Loops in ME3: cut to the beam's length)
    ("sov_laser_a.wav", "BioP_ProEar.pcc", "event", "Play_lvlevnt_proear_reaper_walk_laser", 615934204, 5.0),
    ("sov_laser_b.wav", "BioP_ProEar.pcc", "event", "Play_lvlevnt_proear_reaper_walk_laser", 649093146, 5.0),
    # The Destroyer being fought (2026-12-25): Rannoch's under the fleet's fire, the blast that brings it down,
    # it getting up again, and London's last Destroyer going up (Rannoch's own death has the music in it)
    ("des_hit_1.wav", "BioP_Gth002.pcc", "event", "Play_env_gth002_reaper_hit_01", 816195777),
    ("des_hit_2.wav", "BioP_Gth002.pcc", "event", "Play_env_gth002_reaper_hit_02", 470683019),
    ("des_hit_3.wav", "BioP_Gth002.pcc", "event", "Play_env_gth002_reaper_hit_03", 553927953),
    ("des_hit_4.wav", "BioP_Gth002.pcc", "event", "Play_env_gth002_reaper_hit_04", 241890910),
    ("des_boom.wav", "BioP_Gth002.pcc", "event", "Play_env_gth002_reaper_nuked", 899018778),
    ("des_rise.wav", "BioD_Gth002_310OnFoot.pcc", "stream", "env_gth002_reaper_gets_up_wav", None),
    ("des_death.wav", "BioP_End001.pcc", "stream", "env_end001_final_fight_reaper_destroyed_wav", None),
]


def cut_wav(path: str, seconds: float, fade: float = 0.4) -> float:
    """Shorten a 16-bit WAV to `seconds`, fading out over the last `fade` of them. Gives its length."""
    with wave.open(path, "rb") as w:
        params, frames = w.getparams(), w.readframes(int(w.getframerate() * seconds))
    if params.sampwidth != 2:
        raise RuntimeError(f"{path}: not a 16-bit WAV")
    s = array.array("h", frames)
    n, k = len(s) // params.nchannels, int(params.framerate * fade)
    for i in range(max(0, n - k), n):
        for c in range(params.nchannels):
            s[i * params.nchannels + c] = int(s[i * params.nchannels + c] * (n - i) / k)
    with wave.open(path, "wb") as w:
        w.setparams(params)
        w.writeframes(s.tobytes())
    return n / params.framerate


# From Mass Effect 1 LE, if it is installed beside ME3 (the mod does without it otherwise): Sovereign
# leaving Eden Prime. WAV name, its bank, the name in it, and the part taken (s): the first seconds are
# silence and a far rumble, and its roar is to come as the Reaper gets off the ground.
ME1_AUDIO = [("big_flyaway.wav", "snd_PRO_AL.isb", "AL_PRO_Sovereign_Flyaway.wav", (6.0, 62.0))]


def me1_banks(me3_root: str) -> str:
    """Where ME1 LE keeps its sound banks, going by where ME3 LE is (they share a `Game` folder)."""
    game = os.path.dirname(os.path.abspath(me3_root))
    return os.path.join(game, "ME1", "BioGame", "Content", "Packages", "ISACT")


def mono_part(path: str, start: float, end: float, fade: float = 1.0) -> float:
    """Cut a 16-bit WAV to `start`..`end` (s), mixed to one channel and faded at both ends. Gives its length."""
    with wave.open(path, "rb") as w:
        ch, width, rate = w.getnchannels(), w.getsampwidth(), w.getframerate()
        w.setpos(min(int(start * rate), w.getnframes()))
        frames = w.readframes(int((end - start) * rate))
    if width != 2:
        raise RuntimeError(f"{path}: not a 16-bit WAV")
    s = array.array("h", frames)
    mono = array.array("h", (sum(s[i:i + ch]) // ch for i in range(0, len(s) - ch + 1, ch)))
    n, k = len(mono), int(rate * fade)
    for i in range(min(k, n // 2)):
        mono[i] = mono[i] * i // k
        mono[n - 1 - i] = mono[n - 1 - i] * i // k
    with wave.open(path, "wb") as w:
        w.setnchannels(1)
        w.setsampwidth(2)
        w.setframerate(rate)
        w.writeframes(mono.tobytes())
    return n / rate


def export_me1_audio(me3_root: str, vgmstream_exe: str, out_final_dir: str) -> list[str]:
    """Decode the ME1_AUDIO clips. Gives the names of those made: none if ME1 LE isn't there."""
    made = []
    for wav_name, bank, stream, part in ME1_AUDIO:
        isb = os.path.join(me1_banks(me3_root), bank)
        if not os.path.isfile(isb):
            print(f"  [AUDIO] {wav_name:16s} left out: no Mass Effect 1 LE beside ME3 ({isb})")
            continue
        out_wav = os.path.join(out_final_dir, wav_name)
        os.makedirs(out_final_dir, exist_ok=True)
        for i in range(1, 100):
            meta = subprocess.run([vgmstream_exe, "-m", "-s", str(i), isb], capture_output=True, text=True)
            if meta.returncode != 0:
                raise RuntimeError(f"'{stream}' not found in {isb}")
            if f"stream name: {stream}" in meta.stdout:
                break
        subprocess.run([vgmstream_exe, "-s", str(i), "-o", out_wav, isb], check=True, capture_output=True)
        dur = mono_part(out_wav, *part)
        print(f"  [AUDIO] {wav_name:16s} <- ME1 {bank} ({stream}) -> {dur:.2f}s ({os.path.getsize(out_wav):,} B)")
        made.append(wav_name)
    return made


def export_reaper_audio_pack(me3_root: str, vgmstream_exe: str, out_final_dir: str) -> dict[str, str]:
    """Deterministically extract and decode the ReaperVI spatial WAV files (REAPER_AUDIO_PACK)."""
    cooked = os.path.join(me3_root, "BioGame", "CookedPCConsole")
    os.makedirs(out_final_dir, exist_ok=True)

    pcc_cache = {}
    outputs = {}
    for wav_name, pcc_name, kind, target_name, target_wem_id, *cut in REAPER_AUDIO_PACK:
        if pcc_name not in pcc_cache:
            pcc_cache[pcc_name] = extract_wwise_streams(pcc_name, None, me3_root=me3_root)
        data, _names, _exports, streams = pcc_cache[pcc_name]
        out_wav = os.path.join(out_final_dir, wav_name)

        if kind == "stream":
            match = [s for s in streams if s[0].lower() == target_name.lower()]
            if not match:
                raise RuntimeError(f"WwiseStream '{target_name}' not found in {pcc_name}")
            _, afc, off, sz = match[0]
            with open(os.path.join(cooked, afc), "rb") as af:
                af.seek(off)
                wem = af.read(sz)
        else:
            ev_map = map_hirc_events(data, [target_name])
            if target_name not in ev_map:
                raise RuntimeError(f"WwiseEvent '{target_name}' not found in {pcc_name}")
            _bi, data_off, wems = ev_map[target_name]
            if target_wem_id not in wems:
                raise RuntimeError(f"WEM {target_wem_id} not found under '{target_name}' in {pcc_name}")
            woff, wsz = wems[target_wem_id]
            wem = data[data_off + woff:data_off + woff + wsz]

        dur = decode_to_wav(wem, out_wav, vgmstream_exe=vgmstream_exe)
        if cut:
            dur = cut_wav(out_wav, cut[0])
        print(f"  [AUDIO] {wav_name:16s} <- {pcc_name} ({target_name}) -> {dur:.2f}s ({os.path.getsize(out_wav):,} B)")
        outputs[wav_name] = out_wav
    return outputs


def main():
    ap = argparse.ArgumentParser(description="Extract ReaperVI spatial WAV audio from Mass Effect 3 LE")
    ap.add_argument("--me3-dir", default=DEFAULT_ME3_ROOT, help="Path to Mass Effect LE Game/ME3 directory")
    ap.add_argument("--vgmstream", default=DEFAULT_VGMSTREAM, help="Path to vgmstream-cli.exe")
    ap.add_argument("--out", default=os.path.join(DEFAULT_OUT_DIR, "final"), help="Output directory for the WAV clips")
    ap.add_argument("--me1-only", action="store_true", help="Only the clips from Mass Effect 1 LE (ME1_AUDIO)")
    ap.add_argument("--dump-all", action="store_true", help="Dump all matching Reaper events/streams instead of only the 5 pack WAVs")
    args = ap.parse_args()

    if args.me1_only:
        export_me1_audio(args.me3_dir, args.vgmstream, args.out)
        return
    if not args.dump_all:
        export_reaper_audio_pack(args.me3_dir, args.vgmstream, args.out)
        export_me1_audio(args.me3_dir, args.vgmstream, args.out)
        return

    cooked = os.path.join(args.me3_dir, "BioGame", "CookedPCConsole")
    os.makedirs(args.out, exist_ok=True)
    for pcc in ["BioD_Gth002_220ReaperAwakes.pcc", "BioD_Gth002_310OnFoot.pcc", "BioD_Cat002_080Reapers.pcc"]:
        print(f"=== {pcc} ===")
        data, names, exports, streams = extract_wwise_streams(
            pcc, ["reaper", "beam", "laser", "horn", "roar", "stomp", "foot", "eye"], me3_root=args.me3_dir
        )
        for sname, afc, off, sz in streams:
            with open(os.path.join(cooked, afc), "rb") as af:
                af.seek(off)
                wem = af.read(sz)
            out_wav = os.path.join(args.out, f"stream_{sname}.wav")
            dur = decode_to_wav(wem, out_wav, vgmstream_exe=args.vgmstream)
            print(f"  [STREAM] {sname} ({afc} @ {off:#x}, {sz}B) -> {dur:.2f}s")
        ev_names = [e[2] for e in exports if e[1] == "WwiseEvent" and any(k in e[2].lower() for k in ["reaper", "beam", "laser", "horn", "roar", "stomp", "foot", "eye"])]
        ev_map = map_hirc_events(data, ev_names)
        for ename, (bi, data_off, wems) in sorted(ev_map.items()):
            for wid, (woff, wsz) in wems.items():
                wem = data[data_off + woff:data_off + woff + wsz]
                out_wav = os.path.join(args.out, f"evt_{ename}_{wid}.wav")
                dur = decode_to_wav(wem, out_wav, vgmstream_exe=args.vgmstream)
                print(f"  [EVENT ] {ename} -> WEM {wid} ({wsz}B) -> {dur:.2f}s")


if __name__ == "__main__":
    main()
