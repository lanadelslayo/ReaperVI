"""Resolve named ME3 LE Reaper WwiseEvents and WwiseStreams to clean PCM WAV files."""
import argparse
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
                        if af.read(4) == b"RIFF":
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


# Exact 5 ReaperVI spatial WAV clips mapped from ME3 LE packages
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
]


def export_reaper_audio_pack(me3_root: str, vgmstream_exe: str, out_final_dir: str) -> dict[str, str]:
    """Deterministically extract and decode the ReaperVI spatial WAV files (REAPER_AUDIO_PACK)."""
    cooked = os.path.join(me3_root, "BioGame", "CookedPCConsole")
    os.makedirs(out_final_dir, exist_ok=True)

    pcc_cache = {}
    outputs = {}
    for wav_name, pcc_name, kind, target_name, target_wem_id in REAPER_AUDIO_PACK:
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
        print(f"  [AUDIO] {wav_name:16s} <- {pcc_name} ({target_name}) -> {dur:.2f}s ({os.path.getsize(out_wav):,} B)")
        outputs[wav_name] = out_wav
    return outputs


def main():
    ap = argparse.ArgumentParser(description="Extract ReaperVI spatial WAV audio from Mass Effect 3 LE")
    ap.add_argument("--me3-dir", default=DEFAULT_ME3_ROOT, help="Path to Mass Effect LE Game/ME3 directory")
    ap.add_argument("--vgmstream", default=DEFAULT_VGMSTREAM, help="Path to vgmstream-cli.exe")
    ap.add_argument("--out", default=os.path.join(DEFAULT_OUT_DIR, "final"), help="Output directory for the WAV clips")
    ap.add_argument("--dump-all", action="store_true", help="Dump all matching Reaper events/streams instead of only the 5 pack WAVs")
    args = ap.parse_args()

    if not args.dump_all:
        export_reaper_audio_pack(args.me3_dir, args.vgmstream, args.out)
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
