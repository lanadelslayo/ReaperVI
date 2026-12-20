"""Extract Reaper Wwise audio (.wem -> .wav) from the user's local ME3 LE install.

Decompresses Oodle-compressed LE3 .pcc packages using the game's own
oo2core_8_win64.dll, parses WwiseStream AFC references and embedded WwiseBank
(BKHD/DIDX/DATA) chunks, and decodes selected clips to PCM WAV with vgmstream-cli.
"""
import argparse
import ctypes
import os
import re
import struct
import subprocess

DEFAULT_ME3_ROOT = r"G:\SteamLibrary\steamapps\common\Mass Effect Legendary Edition\Game\ME3"
DEFAULT_VGMSTREAM = r"G:\Game Modding\_tools\vgmstream\vgmstream-cli.exe"
DEFAULT_OUT_DIR = r"G:\Game Modding\_me3_reaper_extract\audio"

# Backwards-compatible defaults for callers that import module constants
ME3_ROOT = DEFAULT_ME3_ROOT
COOKED = os.path.join(ME3_ROOT, "BioGame", "CookedPCConsole")
OODLE_DLL = os.path.join(ME3_ROOT, "Binaries", "Win64", "oo2core_8_win64.dll")
VGMSTREAM = DEFAULT_VGMSTREAM
OUT_DIR = DEFAULT_OUT_DIR

_OODLE_CACHE = {}


def get_oodle(me3_root: str | None = None):
    root = me3_root or ME3_ROOT
    dll_path = os.path.join(root, "Binaries", "Win64", "oo2core_8_win64.dll")
    if dll_path not in _OODLE_CACHE:
        if not os.path.isfile(dll_path):
            raise FileNotFoundError(f"oo2core_8_win64.dll not found at {dll_path}")
        lib = ctypes.WinDLL(dll_path)
        lib.OodleLZ_Decompress.argtypes = [
            ctypes.c_void_p, ctypes.c_size_t,
            ctypes.c_void_p, ctypes.c_size_t,
            ctypes.c_int, ctypes.c_int, ctypes.c_int,
            ctypes.c_void_p, ctypes.c_size_t,
            ctypes.c_void_p, ctypes.c_void_p,
            ctypes.c_void_p, ctypes.c_size_t,
            ctypes.c_int,
        ]
        lib.OodleLZ_Decompress.restype = ctypes.c_ssize_t
        _OODLE_CACHE[dll_path] = lib
    return _OODLE_CACHE[dll_path]


def decompress_pcc(path: str, me3_root: str | None = None) -> bytes:
    raw = open(path, "rb").read()
    magic = struct.unpack_from("<I", raw, 0)[0]
    assert magic == 0x9E2A83C1, f"bad magic {magic:#x}"
    nlen = struct.unpack_from("<i", raw, 12)[0]
    pos = 16 + (nlen if nlen >= 0 else -nlen * 2)
    pkg_flags = struct.unpack_from("<I", raw, pos)[0]
    pos += 4
    if not (pkg_flags & 0x02000000):
        return raw
    # Skip name/export/import/depends/hdrEnd/3x0/guid
    # LE3 header after pkg_flags:
    # u32 extra, nameCount, nameOff, expCount, expOff, impCount, impOff, depOff, hdrEnd, 3*u32, 16B guid
    pos += 4 + 32 + 12 + 16
    gen_count = struct.unpack_from("<I", raw, pos)[0]
    pos += 4 + gen_count * 12
    # EngineVer, CookerVer, extra1, extra2, compFlags, chunkCount
    pos += 16
    comp_flags, chunk_count = struct.unpack_from("<II", raw, pos)
    pos += 8
    chunks = [struct.unpack_from("<4I", raw, pos + i * 16) for i in range(chunk_count)]
    max_end = max(uoff + usz for uoff, usz, _, _ in chunks)
    out = bytearray(max_end)
    out[:chunks[0][0]] = raw[:chunks[0][0]]
    oodle = get_oodle(me3_root) if comp_flags == 0x400 else None
    for uoff, usz, coff, csz in chunks:
        # Chunk header: magic 0x9E2A83C1, block_size, total_comp, total_uncomp
        cmagic, block_sz, tot_c, tot_u = struct.unpack_from("<4I", raw, coff)
        assert cmagic == 0x9E2A83C1, f"bad chunk magic {cmagic:#x} at {coff:#x}"
        nblocks = (tot_u + block_sz - 1) // block_sz
        hdr_off = coff + 16
        blocks = [struct.unpack_from("<2I", raw, hdr_off + i * 8) for i in range(nblocks)]
        src = hdr_off + nblocks * 8
        dst = uoff
        for bc, bu in blocks:
            if comp_flags == 0x400:  # Oodle
                buf = ctypes.create_string_buffer(bu)
                res = oodle.OodleLZ_Decompress(
                    raw[src:src + bc], bc,
                    buf, bu,
                    1, 0, 0, None, 0, None, None, None, 0, 3,
                )
                assert res == bu, f"Oodle decompress failed: {res} != {bu}"
                out[dst:dst + bu] = buf.raw
            else:
                raise RuntimeError(f"unsupported comp_flags {comp_flags:#x}")
            src += bc
            dst += bu
    return bytes(out)


def parse_names(data: bytes):
    nlen = struct.unpack_from("<i", data, 12)[0]
    pos = 16 + (nlen if nlen >= 0 else -nlen * 2) + 8
    name_count, name_off, exp_count, exp_off, imp_count, imp_off = struct.unpack_from("<6I", data, pos)
    names = []
    p = name_off
    for _ in range(name_count):
        slen = struct.unpack_from("<i", data, p)[0]
        p += 4
        if slen < 0:
            raw_s = data[p:p + (-slen) * 2]
            p += (-slen) * 2
            s = raw_s.decode("utf-16-le", "replace").rstrip("\0")
        else:
            raw_s = data[p:p + slen]
            p += slen
            s = raw_s.decode("latin1", "replace").rstrip("\0")
        names.append(s)
    return names, exp_count, exp_off, imp_count, imp_off


def decode_wem(wem_path: str, wav_path: str) -> float:
    r = subprocess.run([VGMSTREAM, "-o", wav_path, wem_path], capture_output=True, text=True)
    if r.returncode != 0:
        return -1.0
    m = re.search(r"stream total samples:\s*(\d+)\s*\(([0-9.]+)\s*seconds", r.stdout)
    return float(m.group(2)) if m else 0.0


def extract_banks_from_pcc(pcc_name: str, tag: str):
    pcc_path = os.path.join(COOKED, pcc_name)
    data = decompress_pcc(pcc_path)
    out_raw = os.path.join(OUT_DIR, "raw", tag)
    os.makedirs(out_raw, exist_ok=True)
    # Find all BKHD chunks in decompressed PCC
    idx = 0
    bank_idx = 0
    while True:
        at = data.find(b"BKHD", idx)
        if at < 0:
            break
        bkhd_sz = struct.unpack_from("<I", data, at + 4)[0]
        if 8 <= bkhd_sz <= 256:
            p = at + 8 + bkhd_sz
            didx = []
            data_off = None
            while p + 8 <= len(data):
                cid = data[p:p + 4]
                csz = struct.unpack_from("<I", data, p + 4)[0]
                if not all(32 <= b < 127 for b in cid) or csz > len(data) - p:
                    break
                if cid == b"DIDX":
                    for i in range(0, csz, 12):
                        wid, woff, wsz = struct.unpack_from("<3I", data, p + 8 + i)
                        didx.append((wid, woff, wsz))
                elif cid == b"DATA":
                    data_off = p + 8
                p += 8 + csz
                if cid == b"HIRC":
                    break
            if didx and data_off is not None:
                print(f"[{tag}] Bank #{bank_idx} at {at:#x}: {len(didx)} embedded WEMs")
                for wid, woff, wsz in didx:
                    wem_bytes = data[data_off + woff:data_off + woff + wsz]
                    if wem_bytes[:4] == b"RIFF":
                        wp = os.path.join(out_raw, f"bank{bank_idx}_{wid}.wem")
                        vp = os.path.join(out_raw, f"bank{bank_idx}_{wid}.wav")
                        open(wp, "wb").write(wem_bytes)
                        dur = decode_wem(wp, vp)
                        print(f"    WEM {wid} ({wsz} B) -> {dur:.2f}s")
                bank_idx += 1
        idx = at + 4
    return data


def dump_afc_streams(afc_name: str, tag: str, min_bytes: int = 8000):
    afc_path = os.path.join(COOKED, afc_name)
    data = open(afc_path, "rb").read()
    out_raw = os.path.join(OUT_DIR, "raw", tag)
    os.makedirs(out_raw, exist_ok=True)
    off = 0
    n = 0
    while off + 8 <= len(data):
        at = data.find(b"RIFF", off)
        if at < 0:
            break
        rsz = struct.unpack_from("<I", data, at + 4)[0] + 8
        if rsz >= min_bytes and at + rsz <= len(data) and data[at + 8:at + 12] == b"WAVE":
            wp = os.path.join(out_raw, f"{tag}_{n:03d}_at{at:x}.wem")
            vp = os.path.join(out_raw, f"{tag}_{n:03d}_at{at:x}.wav")
            open(wp, "wb").write(data[at:at + rsz])
            dur = decode_wem(wp, vp)
            print(f"[{tag}] #{n:03d} off={at:#x} {rsz}B -> {dur:.2f}s")
            n += 1
            off = at + rsz
        else:
            off = at + 4


if __name__ == "__main__":
    os.makedirs(OUT_DIR, exist_ok=True)
    extract_banks_from_pcc("BioD_Gth002_220ReaperAwakes.pcc", "gth002_awakes")
    extract_banks_from_pcc("BioD_Cat002_080Reapers.pcc", "cat002_reapers")
    dump_afc_streams("Wwise_Cat002_NonStreaming.afc", "cat002_nonstream")
