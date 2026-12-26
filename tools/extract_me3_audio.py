"""Reads LE3 .pcc packages from the user's own ME3 LE install, for resolve_me3_audio.py.

Decompresses Oodle-compressed packages using the game's own oo2core_8_win64.dll, and lists their names.
"""
import ctypes
import os
import struct

_OODLE_CACHE = {}


def get_oodle(me3_root: str):
    dll_path = os.path.join(me3_root, "Binaries", "Win64", "oo2core_8_win64.dll")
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


def decompress_pcc(path: str, me3_root: str) -> bytes:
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
