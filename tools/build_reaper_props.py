"""Build 320 m supertall Sovereign-class Reaper RAGE9 props (.zdr/.ztyp) with REAL Mass Effect 3
2K diffuse + 1K normal textures (via VISE 0.9.0 vise-textures .dgtex runtime pool injection),
a blazing 3D molten-metal magnetohydrodynamic beam texture & multi-layer lance mesh, twin
underside front-leg beam projectors (anchored to FrontClav), and BioWare's real SOV_Idle /
SOV_Walk animations baked at 320 m scale.

Key features:
  1. 320 m supertall scale (2.0x skyscraper): splits hull into reaper_sov_hull (lower/mid hull),
     reaper_sov_crest (upper dorsal spire, offset +120 m on Root), and reaper_sov_claws (side
     claws on Legs material) so every part stays well inside RAGE9's +/-128 m cluster grid.
  2. Real Mass Effect 3 textures via VISE 0.9.0 vise-textures (.dgtex in mods/textures/):
     - SovereignA_Body_Diff (2K BC1_UNORM_SRGB, with Spec.B blue-violet emissive lights) + Norm (1K)
     - SovereignA_Legs_Diff (2K BC1_UNORM_SRGB, with Spec.B blue-violet emissive lights) + Norm (1K)
     - Custom seamless blazing molten-metal beam & projector texture (1K BC1_UNORM_SRGB)
     - Matte-satin PALETTE_SHADER SpecularTex kept so metallic armor never turns wet/plastic.
  3. Full RAGE9 culling fix: patches Drawable +0xB0[4] OBBs, +0xB0[0] screen-area thresholds,
     +0xC8 phBoundComposite, Drawable/Model/Archetype bounds (lodDist=8000 m), large-prop flags.
  4. Twin underside front-leg beam projector coordinates extracted directly from FrontClav.
"""
import argparse
import json
import math
import os
import pathlib
import struct
import sys

from PIL import Image, ImageEnhance

DEFAULT_VISE_DIR = r"G:\Game Modding\_tools\VISE"
PSK_PATH = r"G:\Game Modding\_me3_reaper_extract\umodel_out\BioD_Cat002_080Reapers\SkeletalMesh3\SovereignA_MDL.psk"
PSA_PATH = r"G:\Game Modding\_me3_reaper_extract\umodel_out\BioD_Cat002_080Reapers\AnimSet\BioAnimSetData_0.psa"
TEX_DIR = r"G:\Game Modding\_me3_reaper_extract\umodel_out\BioD_Cat002_080Reapers\Texture2D"
DONOR_DR = r"G:\Game Modding\_tools\donor\Prop_Am_Camera_Action_01a.#dr"
DONOR_TYP = r"G:\Game Modding\_tools\donor\am_electronics.#typ"
EMISSIVE_DONOR_DR = r"G:\Game Modding\_tools\donor\le_led_diode_02_red.#dr"
EMISSIVE_DR_FLAGS = (0x00000F3B, 0x000012C1)  # 3888 B sys, 4800 B gfx, shader 0xb755d549 (628-nit HDR emissive)
EMISSIVE_TEX_PARAM = 0x8E0D63EE
STOCK_POOL_1_3 = r"G:\Games\GTA VI\data\ttdb\props\ttdb_props_1_3.ttpf"
STOCK_POOL_1_3_REL = r"data\ttdb\props\ttdb_props_1_3.ttpf"

# Populated dynamically by load_vise_modules(vise_dir)
dgtex = drawable_write = map_types = vmesh = rsc8 = ttpf = vzdr = zdr_slots = None
mm3_64 = DEFAULT_DR_FLAGS = DEFAULT_MODEL = DEFAULT_TYP_FLAGS = PALETTE_SHADER = body_shader = None


def load_vise_modules(vise_dir: str):
    """Load VISE's stream-prop and stream-texture helper modules from any VISE checkout."""
    global dgtex, drawable_write, map_types, vmesh, rsc8, ttpf, vzdr, zdr_slots
    global mm3_64, DEFAULT_DR_FLAGS, DEFAULT_MODEL, DEFAULT_TYP_FLAGS, PALETTE_SHADER, body_shader

    stream_prop_dir = os.path.join(vise_dir, "scripts", "stream-prop")
    stream_tex_dir = os.path.join(vise_dir, "scripts", "stream-texture")
    for d in (stream_prop_dir, stream_tex_dir):
        if not os.path.isdir(d):
            raise FileNotFoundError(f"VISE scripts folder missing: {d}")
        if d not in sys.path:
            sys.path.insert(0, d)

    import dgtex as _dgtex
    import drawable_write as _drawable_write
    import map_types as _map_types
    import mesh as _vmesh
    import rsc8 as _rsc8
    import ttpf as _ttpf
    import zdr as _vzdr
    import zdr_slots as _zdr_slots
    from rhash import mm3_64 as _mm3_64
    from stream_prop import (
        DEFAULT_DR_FLAGS as _DEFAULT_DR_FLAGS,
        DEFAULT_MODEL as _DEFAULT_MODEL,
        DEFAULT_TYP_FLAGS as _DEFAULT_TYP_FLAGS,
        PALETTE_SHADER as _PALETTE_SHADER,
        body_shader as _body_shader,
    )

    dgtex = _dgtex
    drawable_write = _drawable_write
    map_types = _map_types
    vmesh = _vmesh
    rsc8 = _rsc8
    ttpf = _ttpf
    vzdr = _vzdr
    zdr_slots = _zdr_slots
    mm3_64 = _mm3_64
    DEFAULT_DR_FLAGS = _DEFAULT_DR_FLAGS
    DEFAULT_MODEL = _DEFAULT_MODEL
    DEFAULT_TYP_FLAGS = _DEFAULT_TYP_FLAGS
    PALETTE_SHADER = _PALETTE_SHADER
    body_shader = _body_shader

# Verified stock templates in ttdb_props_1_3.ttpf:
TPL_DIFF_2K = 0x2B6AB4FAC09191D1  # BC1_UNORM_SRGB 2048x2048 mips=10 mode=0 (64 KiB tiles)
TPL_DIFF_1K = 0x00484F46C8B0F3E9  # BC1_UNORM_SRGB 1024x1024 mips=9  mode=4 (4 KiB tiles)
TPL_NORM_1K = 0x000C861D4D339DC5  # BC1_UNORM      1024x1024 mips=9  mode=4 (4 KiB tiles)

TARGET_HEIGHT_M = 320.0
CREST_SPLIT_Z_M = 65.0          # local Z above Root where upper spire splits to reaper_sov_crest
CREST_ORIGIN_Z_ON_ROOT = 120.0  # local +Z origin offset of reaper_sov_crest relative to Root
ANIM_BAKE_FPS = 10.0
CREASE_ANGLE_DEG = 32.0

# 14 animated BioWare FK bones baked into reaper_anims.bin (Pose14)
ANIM_BONE_SPECS = [
    ("reaper_sov_hull",    "Root",       None),
    ("reaper_sov_fc_clav", "FrontClav",  {"FrontClav"}),
    ("reaper_sov_fc_up",   "FrontArm01", {"FrontArm01"}),
    ("reaper_sov_fc_lo",   "FrontArm02", {"FrontArm02", "Foot06"}),
    ("reaper_sov_fl_up",   "LeftArm01",  {"LeftArm01"}),
    ("reaper_sov_fl_lo",   "LeftArm02",  {"LeftArm02", "Foot04"}),
    ("reaper_sov_fr_up",   "RightArm01", {"RightArm01"}),
    ("reaper_sov_fr_lo",   "RightArm02", {"RightArm02", "Foot03"}),
    ("reaper_sov_bl_up",   "LeftLeg01",  {"LeftLeg01"}),
    ("reaper_sov_bl_mid",  "LeftLeg02",  {"LeftLeg02"}),
    ("reaper_sov_bl_lo",   "LeftLeg03",  {"LeftLeg03"}),
    ("reaper_sov_br_up",   "RightLeg01", {"RightLeg01"}),
    ("reaper_sov_br_mid",  "RightLeg02", {"RightLeg02"}),
    ("reaper_sov_br_lo",   "RightLeg03", {"RightLeg03"}),
]

# Rigid +90 deg Z quaternion mapping UE3 (+X fwd, +Y left, +Z up) -> RAGE (+X right, +Y fwd, +Z up)
Q_UE3_TO_RAGE = (0.0, 0.0, math.sin(math.pi * 0.25), math.cos(math.pi * 0.25))


def qnorm(q):
    l = math.sqrt(q[0]*q[0] + q[1]*q[1] + q[2]*q[2] + q[3]*q[3]) or 1.0
    return (q[0]/l, q[1]/l, q[2]/l, q[3]/l)


def qconj(q):
    return (-q[0], -q[1], -q[2], q[3])


def qmul(a, b):
    ax, ay, az, aw = a
    bx, by, bz, bw = b
    return (
        aw * bx + ax * bw + ay * bz - az * by,
        aw * by - ax * bz + ay * bw + az * bx,
        aw * bz + ax * by - ay * bx + az * bw,
        aw * bw - ax * bx - ay * by - az * bz,
    )


def qrot(q, v):
    qx, qy, qz, qw = q
    vx, vy, vz = v
    tx = 2.0 * (qy * vz - qz * vy)
    ty = 2.0 * (qz * vx - qx * vz)
    tz = 2.0 * (qx * vy - qy * vx)
    return (
        vx + qw * tx + (qy * tz - qz * ty),
        vy + qw * ty + (qz * tx - qx * tz),
        vz + qw * tz + (qx * ty - qy * tx),
    )


def qaxis_angle(axis, rad):
    ax, ay, az = axis
    l = math.sqrt(ax*ax + ay*ay + az*az) or 1.0
    s = math.sin(rad * 0.5)
    return (ax/l * s, ay/l * s, az/l * s, math.cos(rad * 0.5))


def ue3_to_rage_vec(v):
    return (-v[1], v[0], v[2])


def ue3_to_rage_quat(q):
    return qnorm(qmul(Q_UE3_TO_RAGE, qmul(q, qconj(Q_UE3_TO_RAGE))))


def parse_psk(path: str):
    data = open(path, "rb").read()
    off = 0
    chunks = {}
    while off + 32 <= len(data):
        cid, _, dsz, cnt = struct.unpack_from("<20sIII", data, off)
        off += 32
        name = cid.split(b"\0", 1)[0].decode("ascii", "replace")
        chunks[name] = (off, dsz, cnt)
        off += dsz * cnt

    o, sz, n = chunks["PNTS0000"]
    pts = [struct.unpack_from("<3f", data, o + i * sz) for i in range(n)]

    o, sz, n = chunks["VTXW0000"]
    wedges = [struct.unpack_from("<H2x2fBB", data, o + i * sz)[:4] for i in range(n)]

    o, sz, n = chunks["FACE0000"]
    faces = [struct.unpack_from("<3HBBi", data, o + i * sz)[:4] for i in range(n)]

    o, sz, n = chunks["REFSKELT"]
    bones = []
    for i in range(n):
        bn = data[o + i * sz:o + i * sz + 64].split(b"\0", 1)[0].decode("ascii", "replace")
        _, _, parent = struct.unpack_from("<III", data, o + i * sz + 64)
        qx, qy, qz, qw, px, py, pz = struct.unpack_from("<7f", data, o + i * sz + 76)
        if i > 0:
            qx, qy, qz = -qx, -qy, -qz
        bones.append((bn, parent, qnorm((qx, qy, qz, qw)), (px, py, pz)))

    world_pos, world_rot = [], []
    for i, (bn, parent, q, p) in enumerate(bones):
        if i == 0:
            world_rot.append(q)
            world_pos.append(p)
        else:
            rp = qrot(world_rot[parent], p)
            world_pos.append((world_pos[parent][0] + rp[0], world_pos[parent][1] + rp[1], world_pos[parent][2] + rp[2]))
            world_rot.append(qnorm(qmul(world_rot[parent], q)))

    o, sz, n = chunks["RAWWEIGHTS"]
    best_w = {}
    for i in range(n):
        w, pidx, bidx = struct.unpack_from("<fII", data, o + i * sz)
        if pidx not in best_w or w > best_w[pidx][0]:
            best_w[pidx] = (w, bidx)

    return pts, wedges, faces, bones, world_pos, world_rot, best_w


def parse_psa(path: str):
    data = open(path, "rb").read()
    off = 0
    chunks = {}
    while off + 32 <= len(data):
        cid, _, dsz, cnt = struct.unpack_from("<20sIII", data, off)
        off += 32
        chunks[cid.split(b"\0", 1)[0].decode("ascii", "replace")] = (off, dsz, cnt)
        off += dsz * cnt

    bo, bsz, bn_cnt = chunks["BONENAMES"]
    abones = [data[bo + i * bsz:bo + i * bsz + 64].split(b"\0", 1)[0].decode("ascii", "replace") for i in range(bn_cnt)]
    abone_map = {n: i for i, n in enumerate(abones)}

    so, ssz, sn_cnt = chunks["ANIMINFO"]
    seqs = {}
    for i in range(sn_cnt):
        rec = data[so + i * ssz:so + (i + 1) * ssz]
        sn = rec[:64].split(b"\0", 1)[0].decode("ascii", "replace")
        tb, ri, kcs, kq, kr, tt, ar, sb, frf, nrf = struct.unpack_from("<iiiifffiii", rec, 128)
        seqs[sn] = {"first": frf, "frames": nrf, "rate": ar}

    ko, _, _ = chunks["ANIMKEYS"]
    return data, ko, bn_cnt, abone_map, seqs


def eval_psa_fk(psa_data, ko, bn_cnt, abone_map, bones, frame_idx):
    wp, wr = [], []
    for i, (bn, parent, rq, rp) in enumerate(bones):
        ai = abone_map[bn]
        px, py, pz, qx, qy, qz, qw, _ = struct.unpack_from("<8f", psa_data, ko + (frame_idx * bn_cnt + ai) * 32)
        if i > 0:
            qx, qy, qz = -qx, -qy, -qz
        q = qnorm((qx, qy, qz, qw))
        if i == 0:
            wp.append((px, py, pz))
            wr.append(q)
        else:
            rp_rot = qrot(wr[parent], (px, py, pz))
            wp.append((wp[parent][0] + rp_rot[0], wp[parent][1] + rp_rot[1], wp[parent][2] + rp_rot[2]))
            wr.append(qnorm(qmul(wr[parent], q)))
    return wp, wr


# ---- Real Mass Effect 3 + Molten Metal .dgtex texture preparation --------------------------------

def prepare_me3_diffuse_png(prefix: str, size: int, out_png: pathlib.Path) -> pathlib.Path:
    """Prepare Sovereign's genuine 4K ME3 diffuse texture for RAGE9:
      - Preserves every BioWare armor seam, panel rivet, scorch mark, and copper hydraulic detail.
      - Gently lifts dark shadows so warship plating stays legible during night storm weather.
      - Composites Sovereign's Spec.B blue-violet emissive carapace light mask directly onto diffuse.
    """
    diff = Image.open(os.path.join(TEX_DIR, f"{prefix}_Diff.png")).convert("RGB").resize((size, size), Image.LANCZOS)
    spec = Image.open(os.path.join(TEX_DIR, f"{prefix}_Spec.png")).convert("RGB").resize((size, size), Image.LANCZOS)

    # Gentle shadow lift & panel contrast boost (gamma 0.86 + 1.12 contrast)
    lut = [min(255, int(round(((i / 255.0) ** 0.86) * 255.0))) for i in range(256)]
    diff = diff.point(lut * 3)
    diff = ImageEnhance.Contrast(diff).enhance(1.12)
    diff = ImageEnhance.Brightness(diff).enhance(1.08)

    # Composite ME3 Spec.B emissive mask as iconic Reaper electric blue-violet hull lights
    dr, dg, db = diff.split()
    _, _, em = spec.split()
    em_px = em.tobytes()
    if max(em_px) > 10:
        r_b = bytearray(dr.tobytes())
        g_b = bytearray(dg.tobytes())
        b_b = bytearray(db.tobytes())
        for idx, e in enumerate(em_px):
            if e > 16:
                f = e / 255.0
                r_b[idx] = min(255, int(r_b[idx] + 95.0 * f))
                g_b[idx] = min(255, int(g_b[idx] + 145.0 * f))
                b_b[idx] = min(255, int(b_b[idx] + 255.0 * f))
        diff = Image.merge("RGB", (
            Image.frombytes("L", (size, size), bytes(r_b)),
            Image.frombytes("L", (size, size), bytes(g_b)),
            Image.frombytes("L", (size, size), bytes(b_b)),
        ))

    out_png.parent.mkdir(parents=True, exist_ok=True)
    diff.save(out_png)
    return out_png


def prepare_me3_normal_png(prefix: str, size: int, out_png: pathlib.Path) -> pathlib.Path:
    """Prepare Sovereign's genuine tangent-space ME3 normal map."""
    norm = Image.open(os.path.join(TEX_DIR, f"{prefix}_Norm.png")).convert("RGB").resize((size, size), Image.LANCZOS)
    out_png.parent.mkdir(parents=True, exist_ok=True)
    norm.save(out_png)
    return out_png


def generate_molten_metal_png(size: int, out_png: pathlib.Path) -> pathlib.Path:
    """Generate a blinding white-pink/crimson Destroyer-style Reaper laser core texture
    (zero dark spots — pure incandescent white-pink core with glowing rose-crimson shimmer).
    """
    buf = bytearray(size * size * 3)
    inv = 1.0 / size
    tau = math.tau
    o = 0
    for y in range(size):
        v = y * inv
        vw = 0.08 * math.sin(tau * v * 4.0) + 0.05 * math.cos(tau * v * 9.0)
        for x in range(size):
            u = x * inv
            uw = 0.14 * math.sin(tau * u * 3.0) + 0.08 * math.cos(tau * u * 7.0)
            t = max(0.0, min(1.0, 0.72 + uw + vw))
            # Blinding white-pink incandescent core (255, 195..252, 205..252) with soft crimson tint
            r = 255
            g = int(120 + 132 * t)
            b = int(130 + 122 * t)
            buf[o] = r
            buf[o + 1] = g
            buf[o + 2] = b
            o += 3
    img = Image.frombytes("RGB", (size, size), bytes(buf))
    out_png.parent.mkdir(parents=True, exist_ok=True)
    img.save(out_png)
    return out_png


def build_dgtex_suite(out_dgtex_dir: pathlib.Path, work_png_dir: pathlib.Path) -> dict:
    """Encode all 5 custom textures into VISE 0.9.0 DGTX v2 (.dgtex) files for ttdb_props_1_3.ttpf.
    Returns dict mapping logical slot name -> (final_tex_name, key64, name_hash32).
    """
    pool = ttpf.read_pool_directory(pathlib.Path(STOCK_POOL_1_3))
    out_dgtex_dir.mkdir(parents=True, exist_ok=True)
    work_png_dir.mkdir(parents=True, exist_ok=True)

    print("\nPreparing & encoding genuine Mass Effect 3 + Molten Beam .dgtex textures:")
    body_diff_png = prepare_me3_diffuse_png("SovereignA_Body", 2048, work_png_dir / "reaper_body_diff.png")
    body_norm_png = prepare_me3_normal_png("SovereignA_Body", 1024, work_png_dir / "reaper_body_norm.png")
    legs_diff_png = prepare_me3_diffuse_png("SovereignA_Legs", 2048, work_png_dir / "reaper_legs_diff.png")
    legs_norm_png = prepare_me3_normal_png("SovereignA_Legs", 1024, work_png_dir / "reaper_legs_norm.png")
    molten_png = generate_molten_metal_png(1024, work_png_dir / "reaper_molten_diff.png")

    specs = [
        ("body_diff",   "reaper_sov_body_diff",   body_diff_png, TPL_DIFF_2K, False),
        ("body_norm",   "reaper_sov_body_norm",   body_norm_png, TPL_NORM_1K, True),
        ("legs_diff",   "reaper_sov_legs_diff",   legs_diff_png, TPL_DIFF_2K, False),
        ("legs_norm",   "reaper_sov_legs_norm",   legs_norm_png, TPL_NORM_1K, True),
        ("molten_diff", "reaper_sov_molten_diff", molten_png,    TPL_DIFF_1K, False),
    ]

    result = {}
    used_keys = set()
    for logical, base_name, png_path, tpl_key, is_norm in specs:
        rec = pool["records"][pool["index_of"][tpl_key]]
        info = ttpf.descriptor_fields(rec)
        tile = ttpf.tile_for_mode(info["mode"])
        w, h, used_mips, used_fmt, raw, layout = ttpf.encode_png(
            png_path, info["format"], info["mips"], tile,
            size=(info["width"], info["height"]), normal_map=is_norm,
        )
        pieces = ttpf.template_pieces(pool, rec, len(raw)) or ttpf.level_pieces(layout)
        assert len(pieces) <= 32 and sum(pieces) == len(raw), f"bad pieces for {logical}"

        # Ensure every added texture gets a unique ascending key past pool's last key
        candidate_base = base_name
        salt = 0
        while True:
            name, key, name_hash = dgtex.allocate_add_name(candidate_base, pool, STOCK_POOL_1_3_REL)
            if key not in used_keys:
                used_keys.add(key)
                break
            salt += 1
            candidate_base = f"{base_name}_v{salt}"

        out_path = out_dgtex_dir / f"{logical}.dgtex"
        dgtex.write_dgtex(
            out_path, action=dgtex.ADD, key=key, record=rec, align=tile,
            pool_rel=STOCK_POOL_1_3_REL, data=raw, pieces=pieces,
        )
        result[logical] = {
            "name": name,
            "key": key,
            "name_hash": name_hash,
            "file": str(out_path),
            "size": f"{w}x{h}",
            "format": ttpf.format_name(used_fmt),
        }
        print(f"  [{logical:11s}] '{name}' key=0x{key:016X} {w}x{h} {ttpf.format_name(used_fmt)} "
              f"({len(raw):,} B, {len(pieces)} pieces) -> {out_path.name}")
    return result


# ---- Hard-edged ME3 UV-preserving warship mesh builder -------------------------------------------

def build_textured_warship_mesh(verts, uvs, tris):
    """Build crisp hard-edged (32 deg crease split) mesh preserving Sovereign's ORIGINAL ME3 UVs
    and verifying outward triangle winding + spatial cluster sorting.
    """
    if not tris:
        return vmesh.Mesh()

    # Verify outward winding
    cx = sum(v[0] for v in verts) / len(verts)
    cy = sum(v[1] for v in verts) / len(verts)
    cz = sum(v[2] for v in verts) / len(verts)
    outward_score = 0.0
    for a, b, c in tris:
        va, vb, vc = verts[a], verts[b], verts[c]
        ux, uy, uz = vb[0]-va[0], vb[1]-va[1], vb[2]-va[2]
        vx, vy, vz = vc[0]-va[0], vc[1]-va[1], vc[2]-va[2]
        nx, ny, nz = uy*vz - uz*vy, uz*vx - ux*vz, ux*vy - uy*vx
        mx, my, mz = (va[0]+vb[0]+vc[0])/3.0 - cx, (va[1]+vb[1]+vc[1])/3.0 - cy, (va[2]+vb[2]+vc[2])/3.0 - cz
        outward_score += nx*mx + ny*my + nz*mz
    if outward_score < 0.0:
        tris = [(a, c, b) for a, b, c in tris]

    face_nrm = []
    face_area = []
    vert_faces = [[] for _ in range(len(verts))]
    for fi, (a, b, c) in enumerate(tris):
        va, vb, vc = verts[a], verts[b], verts[c]
        ux, uy, uz = vb[0]-va[0], vb[1]-va[1], vb[2]-va[2]
        vx, vy, vz = vc[0]-va[0], vc[1]-va[1], vc[2]-va[2]
        nx, ny, nz = uy*vz - uz*vy, uz*vx - ux*vz, ux*vy - uy*vx
        area = math.sqrt(nx*nx + ny*ny + nz*nz)
        face_nrm.append((nx / area, ny / area, nz / area) if area > 1e-9 else (0.0, 0.0, 1.0))
        face_area.append(area)
        vert_faces[a].append(fi)
        vert_faces[b].append(fi)
        vert_faces[c].append(fi)

    cos_crease = math.cos(math.radians(CREASE_ANGLE_DEG))
    order = list(range(len(tris)))
    order.sort(key=lambda fi: (
        int(math.floor((verts[tris[fi][0]][2] + verts[tris[fi][1]][2] + verts[tris[fi][2]][2]) / 36.0)),
        int(math.floor((verts[tris[fi][0]][0] + verts[tris[fi][1]][0] + verts[tris[fi][2]][0]) / 36.0)),
        int(math.floor((verts[tris[fi][0]][1] + verts[tris[fi][1]][1] + verts[tris[fi][2]][1]) / 36.0)),
    ))

    m = vmesh.Mesh()
    v_cache = {}
    for fi in order:
        a, b, c = tris[fi]
        fn = face_nrm[fi]
        new_tri = []
        for orig_v in (a, b, c):
            sx = sy = sz = 0.0
            for adj in vert_faces[orig_v]:
                an = face_nrm[adj]
                if fn[0]*an[0] + fn[1]*an[1] + fn[2]*an[2] >= cos_crease:
                    w = face_area[adj] + 1e-6
                    sx += an[0] * w
                    sy += an[1] * w
                    sz += an[2] * w
            sl = math.sqrt(sx*sx + sy*sy + sz*sz) or 1.0
            nx, ny, nz = sx/sl, sy/sl, sz/sl
            u, v = uvs[orig_v]
            key = (orig_v, round(nx * 20), round(ny * 20), round(nz * 20))
            ni = v_cache.get(key)
            if ni is None:
                ni = m.vert(verts[orig_v], (nx, ny, nz), (u, v))
                v_cache[key] = ni
            new_tri.append(ni)
        m.tris.append((new_tri[0], new_tri[1], new_tri[2]))
    return m


def inflate_all_drawable_bounds(zdr_bytes: bytes, sym_extent: float) -> bytes:
    magic, ver, sf, gf = struct.unpack_from("<4I", zdr_bytes, 0)
    sys_size = sf & rsc8.SYSTEM_SIZE_MASK
    r = vzdr.Resource(zdr_bytes[rsc8.HEADER_SIZE:], sys_size)
    dr = vzdr.Drawable(r)
    lo = (-sym_extent, -sym_extent, -sym_extent)
    hi = (sym_extent, sym_extent, sym_extent)
    rad = sym_extent * 1.75

    struct.pack_into("<3ff3f", r.sys, 32, 0.0, 0.0, 0.0, rad, *lo)
    struct.pack_into("<3f", r.sys, 64, *hi)

    for lod in dr.lods:
        if not lod:
            continue
        for model in lod:
            ball = r.sp(model.at + 24)
            if ball is not None:
                drawable_write.write_box(r.sys, ball, lo, hi)
                if len(model.geometries) > 1:
                    for gi in range(len(model.geometries)):
                        drawable_write.write_box(r.sys, ball + 32 * (gi + 1), lo, hi)

    b0 = r.sp(0xB0)
    if b0 is not None:
        p_area, c_area = r.sp(b0 + 0x00), vzdr.u16(r.sys, b0 + 0x08)
        p_obb, c_obb = r.sp(b0 + 0x40), vzdr.u16(r.sys, b0 + 0x48)
        if p_obb is not None and c_obb > 0:
            for i in range(c_obb):
                o = p_obb + i * 0x50
                struct.pack_into("<4f", r.sys, o + 0x00, lo[0], lo[1], lo[2], 0.0)
                struct.pack_into("<4f", r.sys, o + 0x10, hi[0], hi[1], hi[2], 0.0)
                struct.pack_into("<4f", r.sys, o + 0x20, 1.0, 0.0, 0.0, 0.0)
                struct.pack_into("<4f", r.sys, o + 0x30, 0.0, 1.0, 0.0, 0.0)
                struct.pack_into("<4f", r.sys, o + 0x40, 0.0, 0.0, 1.0, 0.0)
        if p_area is not None and c_area >= 4:
            huge_area = 6.0 * (2.0 * sym_extent) ** 2
            for i in range(c_area // 4):
                struct.pack_into("<f", r.sys, p_area + i * 16, huge_area)

    ph = r.sp(0xC8)
    if ph is not None and ph + 0x50 <= len(r.sys):
        struct.pack_into("<f", r.sys, ph + 0x14, rad)
        struct.pack_into("<3f", r.sys, ph + 0x20, *hi)
        struct.pack_into("<3f", r.sys, ph + 0x30, *lo)
        struct.pack_into("<3f", r.sys, ph + 0x40, 0.0, 0.0, 0.0)

    return bytes(zdr_bytes[:rsc8.HEADER_SIZE]) + bytes(r.sys) + bytes(r.gfx)


def patch_archetype_bounds(typ_bytes: bytes, model_name: str, sym_extent: float, lod_dist: float, hd_dist: float) -> bytes:
    m = map_types.Meta(typ_bytes)
    _, ptrs = map_types._archetypes(m)
    p = map_types._find(m, ptrs, model_name)
    assert p is not None, f"model {model_name} not found in generated .ztyp"
    at = m.where(p)
    bmin = (-sym_extent, -sym_extent, -sym_extent)
    bmax = (sym_extent, sym_extent, sym_extent)
    rad = sym_extent * 1.75
    struct.pack_into("<I", m.s, at + 0x30, 0x01000000)
    struct.pack_into("<I", m.s, at + m.field("CBaseArchetypeDef", "flags"), 0x01000000)
    struct.pack_into("<f", m.s, at + m.field("CBaseArchetypeDef", "lodDist"), lod_dist)
    struct.pack_into("<f", m.s, at + m.field("CBaseArchetypeDef", "hdTextureDist"), hd_dist)
    struct.pack_into("<3f", m.s, at + m.field("CBaseArchetypeDef", "bbMin"), *bmin)
    struct.pack_into("<3f", m.s, at + m.field("CBaseArchetypeDef", "bbMax"), *bmax)
    struct.pack_into("<3f", m.s, at + m.field("CBaseArchetypeDef", "bsCentre"), 0.0, 0.0, 0.0)
    struct.pack_into("<f", m.s, at + m.field("CBaseArchetypeDef", "bsRadius"), rad)
    return bytes(m.s)


def export_mesh_to_rage(mesh_obj, name: str, out_stream_dir: str, donor_dr: bytes, donor_typ: bytes,
                        diff_tex: dict, norm_tex: dict | None = None, lod_dist: float = 8000.0):
    body_sh = body_shader(donor_dr, DEFAULT_DR_FLAGS[0])
    lo, hi = mesh_obj.bounds()
    max_ext = max(max(abs(lo[k]), abs(hi[k])) for k in range(3))
    print(f"  [{name:18s}] verts={len(mesh_obj.pos):5d} tris={len(mesh_obj.tris):5d} lo={[round(x,1) for x in lo]} hi={[round(x,1) for x in hi]} max={max_ext:.1f}m")
    assert max_ext < 126.0, f"{name} exceeds RAGE9 128m cluster cell limit ({max_ext:.1f}m)!"

    sym_extent = max(110.0, max_ext * 1.65)
    zdr_bytes = drawable_write.transplant(
        donor_dr, DEFAULT_DR_FLAGS[0], DEFAULT_DR_FLAGS[1],
        [[(body_sh, mesh_obj)]], body_sh, [2400.0, 4200.0, 6200.0, 9998.0],
    )
    # Copy PALETTE_SHADER's matte-satin rough SpecularTex so armor never looks like wet glossy plastic,
    # then patch DiffuseTex (+ BumpTex) to our real Mass Effect 3 / molten-metal .dgtex textures!
    zdr_bytes = drawable_write.share_textures(
        zdr_bytes, PALETTE_SHADER, body_sh,
        [drawable_write.SPECULAR_TEX],
    )
    slot_map = {
        drawable_write.DIFFUSE_TEX: (diff_tex["key"], diff_tex["name_hash"]),
    }
    if norm_tex is not None:
        slot_map[0x1E77BF4C] = (norm_tex["key"], norm_tex["name_hash"])  # BumpTex
    zdr_bytes = zdr_slots.patch_slots(zdr_bytes, slot_map)
    zdr_bytes = inflate_all_drawable_bounds(zdr_bytes, sym_extent)

    typ_sys = map_types.make(donor_typ, DEFAULT_MODEL, name)
    typ_sys = patch_archetype_bounds(typ_sys, name, sym_extent, lod_dist=lod_dist, hd_dist=4500.0)
    ztyp_bytes = map_types.resource(typ_sys, DEFAULT_TYP_FLAGS[0], DEFAULT_TYP_FLAGS[1])

    addon_dir = os.path.join(out_stream_dir, "addon")
    os.makedirs(addon_dir, exist_ok=True)
    open(os.path.join(addon_dir, f"{name}.zdr"), "wb").write(zdr_bytes)
    open(os.path.join(addon_dir, f"{name}.ztyp"), "wb").write(ztyp_bytes)
    return {
        "name": name,
        "mm3_64": f"0x{mm3_64(name):016X}",
        "verts": len(mesh_obj.pos),
        "tris": len(mesh_obj.tris),
        "lo": [round(x, 2) for x in lo],
        "hi": [round(x, 2) for x in hi],
        "sym_extent": round(sym_extent, 1),
    }


def make_projector_core_mesh(radius: float = 3.6):
    """Blazing molten-metal projector aperture seated in each underside FrontClav cannon."""
    m = vmesh.Mesh()
    rings, segs = 10, 16
    for r in range(rings + 1):
        phi = math.pi * r / rings
        z = radius * math.cos(phi)
        sr = radius * math.sin(phi)
        v = r / rings
        for s in range(segs):
            th = math.tau * s / segs
            u = s / segs
            nx, ny, nz = math.sin(phi) * math.cos(th), math.sin(phi) * math.sin(th), math.cos(phi)
            m.vert((sr * math.cos(th), sr * math.sin(th), z), (nx, ny, nz), (u, v))
    for r in range(rings):
        for s in range(segs):
            s1 = (s + 1) % segs
            a, b, c, d = r*segs + s, r*segs + s1, (r+1)*segs + s1, (r+1)*segs + s
            if r > 0:
                m.tris.append((a, b, c))
            if r < rings - 1:
                m.tris.append((a, c, d))
    return m


def export_emissive_mesh_to_rage(mesh_obj, name: str, out_stream_dir: str,
                                 emissive_donor_dr: bytes, donor_typ: bytes,
                                 emissive_tex: dict, lod_dist: float = 8000.0):
    """Export a truly self-lit HDR emissive RAGE9 prop using le_led_diode_02_red.#dr
    (shader 0xb755d549, 628-nit HDR bloom in both daylight and storm night!).
    Preserves the emissive donor's 16-byte VB header prefix (bytes 0..15) while updating
    vertex stream offsets at bytes 16..92.
    """
    lo, hi = mesh_obj.bounds()
    max_ext = max(max(abs(lo[k]), abs(hi[k])) for k in range(3))
    print(f"  [{name:18s}] (EMISSIVE) verts={len(mesh_obj.pos):5d} tris={len(mesh_obj.tris):5d} lo={[round(x,1) for x in lo]} hi={[round(x,1) for x in hi]} max={max_ext:.1f}m")
    assert max_ext < 126.0, f"{name} exceeds RAGE9 128m cluster cell limit ({max_ext:.1f}m)!"

    # Save each LOD VB's 16-byte emissive prefix before transplant, AND prevent single-geometry
    # models from overwriting g.desc (RAGE9 omits per-geometry AABBs when len(geometries) == 1!).
    orig_vb = drawable_write.vertex_buffer
    orig_wb = drawable_write.write_box
    r_chk = vzdr.Resource(emissive_donor_dr, EMISSIVE_DR_FLAGS[0] & rsc8.SYSTEM_SIZE_MASK)
    dr_chk = vzdr.Drawable(r_chk)
    single_geom_balls = {
        r_chk.sp(m.at + 24)
        for lod in dr_chk.lods if lod
        for m in lod if len(m.geometries) == 1
    }

    def _vb_preserve_prefix(old_vb, slots, mesh, colours):
        prefix = bytes(old_vb[:16])
        clean_vb = bytes(16) + bytes(old_vb[16:])
        out_bytes, offsets, vwords = orig_vb(clean_vb, slots, mesh, colours)
        return prefix + out_bytes[16:], offsets, vwords

    def _wb_safe(sys_, at, b_lo, b_hi):
        if (at - 32) in single_geom_balls:
            return  # do NOT overwrite g.desc immediately following single-geometry model AABB!
        orig_wb(sys_, at, b_lo, b_hi)

    sym_extent = max(110.0, max_ext * 1.65)
    drawable_write.vertex_buffer = _vb_preserve_prefix
    drawable_write.write_box = _wb_safe
    try:
        zdr_bytes = drawable_write.transplant(
            emissive_donor_dr, EMISSIVE_DR_FLAGS[0], EMISSIVE_DR_FLAGS[1],
            [[(0, mesh_obj)]], 0, [2400.0, 4200.0, 6200.0, 9998.0],
        )
    finally:
        drawable_write.vertex_buffer = orig_vb
        drawable_write.write_box = orig_wb
    # Point BOTH DiffuseTex and EmissiveTex at our molten-tinted crimson laser texture!
    zdr_bytes = zdr_slots.patch_slots(zdr_bytes, {
        drawable_write.DIFFUSE_TEX: (emissive_tex["key"], emissive_tex["name_hash"]),
        EMISSIVE_TEX_PARAM:         (emissive_tex["key"], emissive_tex["name_hash"]),
    })
    zdr_bytes = inflate_all_drawable_bounds(zdr_bytes, sym_extent)

    typ_sys = map_types.make(donor_typ, DEFAULT_MODEL, name)
    typ_sys = patch_archetype_bounds(typ_sys, name, sym_extent, lod_dist=lod_dist, hd_dist=4500.0)
    ztyp_bytes = map_types.resource(typ_sys, DEFAULT_TYP_FLAGS[0], DEFAULT_TYP_FLAGS[1])

    addon_dir = os.path.join(out_stream_dir, "addon")
    os.makedirs(addon_dir, exist_ok=True)
    open(os.path.join(addon_dir, f"{name}.zdr"), "wb").write(zdr_bytes)
    open(os.path.join(addon_dir, f"{name}.ztyp"), "wb").write(ztyp_bytes)
    return {
        "name": name,
        "mm3_64": f"0x{mm3_64(name):016X}",
        "verts": len(mesh_obj.pos),
        "tris": len(mesh_obj.tris),
        "lo": [round(x, 2) for x in lo],
        "hi": [round(x, 2) for x in hi],
        "sym_extent": round(sym_extent, 1),
        "emissive": True,
    }


def make_molten_beam_mesh(length: float = 80.0, radius: float = 1.05):
    """Razor-straight, clean self-lit HDR molten-tinted crimson laser lance (no floating spaghetti strands!).
    Paired with GTA VI's 628-nit emissive shader for native DX12 HDR bloom in daylight and night.
    """
    half = length * 0.5
    m = vmesh.Mesh()
    rings = 8
    segs = 16
    for ri in range(rings + 1):
        t = ri / rings
        y = -half + t * length
        # Subtle high-energy pulse taper along the straight laser shaft (stays razor-straight!)
        r = radius * (1.0 + 0.04 * math.sin(math.tau * t * 2.0))
        for s in range(segs):
            a = math.tau * s / segs
            nx, nz = math.cos(a), math.sin(a)
            m.vert((r * nx, y, r * nz), (nx, 0.0, nz), (s / segs, t * 1.5))
    for ri in range(rings):
        for s in range(segs):
            s1 = (s + 1) % segs
            a0 = ri * segs + s
            a1 = ri * segs + s1
            b0 = (ri + 1) * segs + s
            b1 = (ri + 1) * segs + s1
            m.tris.extend([(a0, b0, b1), (a0, b1, a1)])
    return m


# ---- BioWare animation baking at target height ---------------------------------------------------

def build_landing_descend_pose(bones, rwp, rwr, bone_idx, scale: float):
    extra_world_rot = {
        "FrontClav":  qaxis_angle((0, 1, 0), math.radians(14.0)),
        "FrontArm01": qaxis_angle((0, 1, 0), math.radians(24.0)),
        "FrontArm02": qaxis_angle((0, 1, 0), math.radians(46.0)),
        "LeftArm01":  qmul(qaxis_angle((1, 0, 0), math.radians(-16.0)), qaxis_angle((0, 1, 0), math.radians(10.0))),
        "LeftArm02":  qmul(qaxis_angle((1, 0, 0), math.radians(-42.0)), qaxis_angle((0, 1, 0), math.radians(18.0))),
        "RightArm01": qmul(qaxis_angle((1, 0, 0), math.radians(16.0)),  qaxis_angle((0, 1, 0), math.radians(10.0))),
        "RightArm02": qmul(qaxis_angle((1, 0, 0), math.radians(42.0)),  qaxis_angle((0, 1, 0), math.radians(18.0))),
        "LeftLeg01":  qmul(qaxis_angle((1, 0, 0), math.radians(-14.0)), qaxis_angle((0, 1, 0), math.radians(-18.0))),
        "LeftLeg02":  qmul(qaxis_angle((1, 0, 0), math.radians(-30.0)), qaxis_angle((0, 1, 0), math.radians(-36.0))),
        "LeftLeg03":  qmul(qaxis_angle((1, 0, 0), math.radians(-44.0)), qaxis_angle((0, 1, 0), math.radians(-50.0))),
        "RightLeg01": qmul(qaxis_angle((1, 0, 0), math.radians(14.0)),  qaxis_angle((0, 1, 0), math.radians(-18.0))),
        "RightLeg02": qmul(qaxis_angle((1, 0, 0), math.radians(30.0)),  qaxis_angle((0, 1, 0), math.radians(-36.0))),
        "RightLeg03": qmul(qaxis_angle((1, 0, 0), math.radians(44.0)),  qaxis_angle((0, 1, 0), math.radians(-50.0))),
    }
    lwp = list(rwp)
    lwr = list(rwr)
    for i, (bn, parent, rq, rp) in enumerate(bones):
        if i == 0:
            continue
        rel_rest = (rwp[i][0] - rwp[parent][0], rwp[i][1] - rwp[parent][1], rwp[i][2] - rwp[parent][2])
        p_wdelta = qnorm(qmul(lwr[parent], qconj(rwr[parent])))
        rel_rot = qrot(p_wdelta, rel_rest)
        lwp[i] = (lwp[parent][0] + rel_rot[0], lwp[parent][1] + rel_rot[1], lwp[parent][2] + rel_rot[2])
        if bn in extra_world_rot:
            lwr[i] = qnorm(qmul(extra_world_rot[bn], rwr[i]))
        else:
            lwr[i] = qnorm(qmul(p_wdelta, rwr[i]))

    foot_bones = ["Foot06", "Foot04", "Foot03", "LeftLeg03", "RightLeg03"]
    min_z = min(lwp[bone_idx[fb]][2] for fb in foot_bones)
    root_x = lwp[bone_idx["Root"]][0]
    poses = []
    for _, drive_bone, _ in ANIM_BONE_SPECS:
        bi = bone_idx[drive_bone]
        p = ((lwp[bi][0] - root_x) * scale, lwp[bi][1] * scale, (lwp[bi][2] - min_z) * scale)
        q_delta_ue3 = qnorm(qmul(lwr[bi], qconj(rwr[bi])))
        poses.append((ue3_to_rage_vec(p), ue3_to_rage_quat(q_delta_ue3)))
    return poses


def bake_bioware_animations(bones, rwp, rwr, bone_idx, scale: float, height_m: float, out_bin_path: str):
    psa_data, ko, bn_cnt, abone_map, seqs = parse_psa(PSA_PATH)
    idle_info = seqs["SOV_Idle"]
    walk_info = seqs["SOV_Walk"]
    h_mult = height_m / 160.0

    def extract_pose(frame_idx, ref_x_cm: float):
        wp, wr = eval_psa_fk(psa_data, ko, bn_cnt, abone_map, bones, frame_idx)
        poses = []
        for _, drive_bone, _ in ANIM_BONE_SPECS:
            bi = bone_idx[drive_bone]
            p = ((wp[bi][0] - ref_x_cm) * scale, wp[bi][1] * scale, wp[bi][2] * scale)
            q_delta_ue3 = qnorm(qmul(wr[bi], qconj(rwr[bi])))
            poses.append((ue3_to_rage_vec(p), ue3_to_rage_quat(q_delta_ue3)))
        return poses, wp

    wp_idle0, wr_idle0 = eval_psa_fk(psa_data, ko, bn_cnt, abone_map, bones, idle_info["first"])
    ref_x_cm = wp_idle0[bone_idx["Root"]][0]

    landing_poses = build_landing_descend_pose(bones, rwp, rwr, bone_idx, scale)
    step = max(1, int(round(idle_info["rate"] / ANIM_BAKE_FPS)))
    idle_frames = [extract_pose(idle_info["first"] + k, ref_x_cm)[0] for k in range(0, idle_info["frames"], step)]

    front_feet = ["Foot06", "Foot04", "Foot03"]
    all_feet = [
        ("Foot06", 3, 0.8 * h_mult),
        ("Foot04", 5, 0.8 * h_mult),
        ("Foot03", 7, 0.8 * h_mult),
        ("LeftLeg03", 10, 10.6 * h_mult),
        ("RightLeg03", 13, 10.6 * h_mult),
    ]
    raw_vels, stomp_events = [], []
    prev_fx = None
    prev_air = {fn: False for fn, _, _ in all_feet}
    for k in range(walk_info["frames"]):
        wp, _ = eval_psa_fk(psa_data, ko, bn_cnt, abone_map, bones, walk_info["first"] + k)
        fx = {f: wp[bone_idx[f]][0] * scale for f in front_feet}
        fz = {fn: wp[bone_idx[fn]][2] * scale for fn, _, _ in all_feet}
        for fn, part_i, thr in all_feet:
            air = fz[fn] > thr
            if prev_air[fn] and not air:
                p_cm = wp[bone_idx[fn]]
                floc = ue3_to_rage_vec(((p_cm[0] - ref_x_cm) * scale, p_cm[1] * scale, max(0.0, p_cm[2] * scale)))
                stomp_events.append((k / walk_info["rate"], part_i, floc))
            prev_air[fn] = air
        if prev_fx is not None:
            dxs = [prev_fx[f] - fx[f] for f in front_feet if fz[f] < 0.5 * h_mult]
            if dxs:
                dxs.sort()
                raw_vels.append(max(0.15 * h_mult, min(1.8 * h_mult, dxs[len(dxs) // 2] * walk_info["rate"])))
            else:
                raw_vels.append(0.85 * h_mult)
        else:
            raw_vels.append(0.85 * h_mult)
        prev_fx = fx

    walk_frames = []
    for k in range(0, walk_info["frames"], step):
        poses, _ = extract_pose(walk_info["first"] + k, ref_x_cm)
        v_win = raw_vels[k:min(len(raw_vels), k + step)]
        walk_frames.append((sum(v_win) / max(1, len(v_win)), poses))

    avg_vel = sum(v for v, _ in walk_frames) / max(1, len(walk_frames))

    buf = bytearray()
    buf += struct.pack("<4sIfIII", b"RVI2", len(ANIM_BONE_SPECS), ANIM_BAKE_FPS, len(idle_frames), len(walk_frames), len(stomp_events))
    for p, q in landing_poses:
        buf += struct.pack("<7f", p[0], p[1], p[2], q[0], q[1], q[2], q[3])
    for frame_poses in idle_frames:
        for p, q in frame_poses:
            buf += struct.pack("<7f", p[0], p[1], p[2], q[0], q[1], q[2], q[3])
    for v_mps, frame_poses in walk_frames:
        buf += struct.pack("<f", v_mps)
        for p, q in frame_poses:
            buf += struct.pack("<7f", p[0], p[1], p[2], q[0], q[1], q[2], q[3])
    for t_s, part_i, floc in stomp_events:
        buf += struct.pack("<fI3f", t_s, part_i, floc[0], floc[1], floc[2])

    os.makedirs(os.path.dirname(out_bin_path), exist_ok=True)
    open(out_bin_path, "wb").write(buf)
    print(f"Baked BioWare animations -> {out_bin_path} ({len(buf):,} B): idle={len(idle_frames)}f, walk={len(walk_frames)}f, avg_vel={avg_vel:.2f} m/s, stomps={len(stomp_events)}")
    return wp_idle0, wr_idle0, ref_x_cm, avg_vel


def main():
    global PSK_PATH, PSA_PATH, TEX_DIR, DONOR_DR, DONOR_TYP, STOCK_POOL_1_3

    repo_root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    ap = argparse.ArgumentParser(description="Build 320 m Sovereign-class Reaper RAGE9 props, .dgtex textures, and animations")
    ap.add_argument("--vise-dir", default=DEFAULT_VISE_DIR, help="Path to local VISE repo clone")
    ap.add_argument("--psk", default=PSK_PATH, help="Path to extracted SovereignA_MDL.psk")
    ap.add_argument("--psa", default=PSA_PATH, help="Path to extracted BioAnimSetData_0.psa")
    ap.add_argument("--tex-dir", default=TEX_DIR, help="Directory with extracted SovereignA_*_{Diff,Norm,Spec}.png")
    ap.add_argument("--donor-dr", default=DONOR_DR, help="Path to extracted Prop_Am_Camera_Action_01a.#dr")
    ap.add_argument("--donor-typ", default=DONOR_TYP, help="Path to extracted am_electronics.#typ")
    ap.add_argument("--stock-pool", default=STOCK_POOL_1_3, help="Path to GTA VI data/ttdb/props/ttdb_props_1_3.ttpf")
    ap.add_argument("--height", type=float, default=TARGET_HEIGHT_M)
    ap.add_argument("--out", default=r"G:\Game Modding\_me3_reaper_extract\rage9_stream")
    ap.add_argument("--dgtex-out", default=r"G:\Game Modding\_me3_reaper_extract\dgtex_out")
    ap.add_argument("--meta", default=os.path.join(repo_root, "reaper_rig_meta.json"))
    ap.add_argument("--anims", default=os.path.join(repo_root, "src", "reaper_anims.bin"))
    args = ap.parse_args()

    PSK_PATH = args.psk
    PSA_PATH = args.psa
    TEX_DIR = args.tex_dir
    DONOR_DR = args.donor_dr
    DONOR_TYP = args.donor_typ
    STOCK_POOL_1_3 = args.stock_pool
    load_vise_modules(args.vise_dir)

    pts, wedges, faces, bones, rwp, rwr, best_w = parse_psk(PSK_PATH)
    bone_names = [b[0] for b in bones]
    bone_idx = {b[0]: i for i, b in enumerate(bones)}

    z_min = min(p[2] for p in pts)
    z_max = max(p[2] for p in pts)
    scale = args.height / (z_max - z_min)
    print(f"Raw Sovereign Z=[{z_min:.1f}, {z_max:.1f}] -> scale={scale:.6f} -> {args.height:.1f} m tall")

    # 1. Build genuine ME3 + molten-metal .dgtex textures first so we get their hashed keys/nameHashes
    dgtex_map = build_dgtex_suite(
        pathlib.Path(args.dgtex_out),
        pathlib.Path(args.dgtex_out) / "_png_work",
    )

    # 2. Bake BioWare animations at target height
    idle0_wp, idle0_wr, _, avg_walk_vel = bake_bioware_animations(bones, rwp, rwr, bone_idx, scale, args.height, args.anims)

    # 3. Assign every bone to a rigid articulated part; fold static upper claws into SOV_Idle frame 0
    bone_to_part = {}
    for bi, bn in enumerate(bone_names):
        if "Claw" in bn:
            bone_to_part[bi] = "reaper_sov_claws"
            continue
        assigned = "reaper_sov_hull"
        for part_name, _, bset in ANIM_BONE_SPECS[1:]:
            if bn in bset:
                assigned = part_name
                break
        bone_to_part[bi] = assigned

    root_bi = bone_idx["Root"]
    inv_idle0_root_q = qconj(idle0_wr[root_bi])
    hull_static_pts = list(pts)
    for pidx, (_, bi) in best_w.items():
        if bone_to_part.get(bi) in ("reaper_sov_hull", "reaper_sov_claws") and bi != root_bi:
            v_rel = (pts[pidx][0] - rwp[bi][0], pts[pidx][1] - rwp[bi][1], pts[pidx][2] - rwp[bi][2])
            q_d = qnorm(qmul(idle0_wr[bi], qconj(rwr[bi])))
            v_idle_w = qrot(q_d, v_rel)
            v_idle_w = (idle0_wp[bi][0] + v_idle_w[0], idle0_wp[bi][1] + v_idle_w[1], idle0_wp[bi][2] + v_idle_w[2])
            v_from_iroot = (v_idle_w[0] - idle0_wp[root_bi][0], v_idle_w[1] - idle0_wp[root_bi][1], v_idle_w[2] - idle0_wp[root_bi][2])
            v_in_rroot = qrot(qnorm(qmul(rwr[root_bi], inv_idle0_root_q)), v_from_iroot)
            hull_static_pts[pidx] = (rwp[root_bi][0] + v_in_rroot[0], rwp[root_bi][1] + v_in_rroot[1], rwp[root_bi][2] + v_in_rroot[2])

    # Partition faces into 16 rigid body parts (splitting hull > CREST_SPLIT_Z_M into reaper_sov_crest!)
    all_body_names = [
        ("reaper_sov_hull",    "Root",       (0.0, 0.0, 0.0),                     "body"),
        ("reaper_sov_crest",   "Root",       (0.0, 0.0, CREST_ORIGIN_Z_ON_ROOT),  "body"),
        ("reaper_sov_claws",   "Root",       (0.0, 0.0, 0.0),                     "legs"),
        ("reaper_sov_fc_clav", "FrontClav",  (0.0, 0.0, 0.0),                     "body"),
        ("reaper_sov_fc_up",   "FrontArm01", (0.0, 0.0, 0.0),                     "legs"),
        ("reaper_sov_fc_lo",   "FrontArm02", (0.0, 0.0, 0.0),                     "legs"),
        ("reaper_sov_fl_up",   "LeftArm01",  (0.0, 0.0, 0.0),                     "legs"),
        ("reaper_sov_fl_lo",   "LeftArm02",  (0.0, 0.0, 0.0),                     "legs"),
        ("reaper_sov_fr_up",   "RightArm01", (0.0, 0.0, 0.0),                     "legs"),
        ("reaper_sov_fr_lo",   "RightArm02", (0.0, 0.0, 0.0),                     "legs"),
        ("reaper_sov_bl_up",   "LeftLeg01",  (0.0, 0.0, 0.0),                     "legs"),
        ("reaper_sov_bl_mid",  "LeftLeg02",  (0.0, 0.0, 0.0),                     "legs"),
        ("reaper_sov_bl_lo",   "LeftLeg03",  (0.0, 0.0, 0.0),                     "legs"),
        ("reaper_sov_br_up",   "RightLeg01", (0.0, 0.0, 0.0),                     "legs"),
        ("reaper_sov_br_mid",  "RightLeg02", (0.0, 0.0, 0.0),                     "legs"),
        ("reaper_sov_br_lo",   "RightLeg03", (0.0, 0.0, 0.0),                     "legs"),
    ]
    part_faces = {name: [] for name, _, _, _ in all_body_names}
    root_z_cm = rwp[root_bi][2]
    for w0, w1, w2, mat in faces:
        p0, p1, p2 = wedges[w0][0], wedges[w1][0], wedges[w2][0]
        b0 = best_w.get(p0, (0.0, 0))[1]
        b1 = best_w.get(p1, (0.0, 0))[1]
        b2 = best_w.get(p2, (0.0, 0))[1]
        votes = [bone_to_part.get(b, "reaper_sov_hull") for b in (b0, b1, b2)]
        part = votes[0] if (votes[0] == votes[1] or votes[0] == votes[2]) else votes[1]
        if part == "reaper_sov_hull":
            # Split upper dorsal spire into reaper_sov_crest so both hull & crest stay < 80 m max_ext!
            avg_z_m = ((hull_static_pts[p0][2] + hull_static_pts[p1][2] + hull_static_pts[p2][2]) / 3.0 - root_z_cm) * scale
            if avg_z_m > CREST_SPLIT_Z_M:
                part = "reaper_sov_crest"
            elif mat == 1:
                # Any residual Legs-material face on hip/clav socket goes with claws (also Root-driven)
                part = "reaper_sov_claws"
        part_faces[part].append((w0, w1, w2, mat))

    donor_dr = open(DONOR_DR, "rb").read()
    donor_typ = open(DONOR_TYP, "rb").read()

    meta = {
        "height_m": args.height,
        "scale": scale,
        "base_walk_vel_mps": round(avg_walk_vel, 3),
        "crest_origin_on_root_m": [0.0, 0.0, CREST_ORIGIN_Z_ON_ROOT],
        "dgtex": {k: {"name": v["name"], "key": f"0x{v['key']:016X}", "size": v["size"], "format": v["format"]} for k, v in dgtex_map.items()},
        "parts": {},
    }

    print("\nBuilding 18 ME3-textured non-culling 320 m RAGE9 props (.zdr/.ztyp):")
    for part_name, drive_bone, origin_off_rage, tex_group in all_body_names:
        orig_cm = rwp[bone_idx[drive_bone]]
        src_pts = hull_static_pts if drive_bone == "Root" else pts
        vmap = {}
        local_verts, local_uvs, local_tris = [], [], []
        for w0, w1, w2, mat in part_faces[part_name]:
            tri = []
            for wi in (w0, w1, w2):
                pidx, u, v, _ = wedges[wi]
                key = (pidx, round(u, 4), round(v, 4))
                if key not in vmap:
                    vmap[key] = len(local_verts)
                    p = src_pts[pidx]
                    d_ue3 = ((p[0] - orig_cm[0]) * scale, (p[1] - orig_cm[1]) * scale, (p[2] - orig_cm[2]) * scale)
                    vr = ue3_to_rage_vec(d_ue3)
                    local_verts.append((vr[0] - origin_off_rage[0], vr[1] - origin_off_rage[1], vr[2] - origin_off_rage[2]))
                    local_uvs.append((u, v))
                tri.append(vmap[key])
            local_tris.append((tri[0], tri[2], tri[1]))

        mesh_obj = build_textured_warship_mesh(local_verts, local_uvs, local_tris)
        diff_tex = dgtex_map["body_diff"] if tex_group == "body" else dgtex_map["legs_diff"]
        norm_tex = dgtex_map["body_norm"] if tex_group == "body" else dgtex_map["legs_norm"]
        info = export_mesh_to_rage(mesh_obj, part_name, args.out, donor_dr, donor_typ, diff_tex=diff_tex, norm_tex=norm_tex)
        info["drive_bone"] = drive_bone
        info["tex_group"] = tex_group
        meta["parts"][part_name] = info

    # Twin molten-metal projector cores seated inside the TWO underside front-leg projectors on FrontClav!
    fc_cm = rwp[bone_idx["FrontClav"]]
    fc_o_rage = ue3_to_rage_vec((fc_cm[0] * scale, fc_cm[1] * scale, fc_cm[2] * scale))
    # Exact centers of the two lower symmetrical FrontClav projector barrels directly underside FrontArm01:
    # rest pose: (±7.38, 26.87, 51.14) at 320 m -> FrontClav-local: (±7.38, -4.23, -18.37)
    fc_bi = bone_idx["FrontClav"]
    fc_l_pts, fc_r_pts = [], []
    for pidx, (_, bi) in best_w.items():
        if bi != fc_bi:
            continue
        vr = ue3_to_rage_vec(((pts[pidx][0] - fc_cm[0]) * scale, (pts[pidx][1] - fc_cm[1]) * scale, (pts[pidx][2] - fc_cm[2]) * scale))
        if vr[2] < -14.0 * (args.height / 320.0):
            if vr[0] < -3.0 * (args.height / 320.0):
                fc_l_pts.append(vr)
            elif vr[0] > 3.0 * (args.height / 320.0):
                fc_r_pts.append(vr)
    proj_l = [round(sum(p[k] for p in fc_l_pts) / len(fc_l_pts), 3) for k in range(3)]
    proj_r = [round(sum(p[k] for p in fc_r_pts) / len(fc_r_pts), 3) for k in range(3)]
    meta["projectors_local_on_fc_clav_m"] = {"left": proj_l, "right": proj_r}
    print(f"\nTwin FrontClav underside projectors (FrontClav-local): L={proj_l}, R={proj_r} (fc_origin={[round(x,2) for x in fc_o_rage]})")

    eye_mesh = make_projector_core_mesh(radius=1.85 * (args.height / 320.0))
    meta["parts"]["reaper_sov_eye"] = export_mesh_to_rage(
        eye_mesh, "reaper_sov_eye", args.out, donor_dr, donor_typ,
        diff_tex=dgtex_map["molten_diff"], norm_tex=None,
    )

    beam_mesh = make_molten_beam_mesh(length=80.0, radius=0.45 * (args.height / 320.0))
    meta["parts"]["reaper_sov_beam"] = export_mesh_to_rage(
        beam_mesh, "reaper_sov_beam", args.out, donor_dr, donor_typ,
        diff_tex=dgtex_map["molten_diff"], norm_tex=None,
    )
    meta["beam_segment_length_m"] = 80.0

    os.makedirs(os.path.dirname(args.meta), exist_ok=True)
    with open(args.meta, "w", encoding="utf-8") as f:
        json.dump(meta, f, indent=2)
    print(f"\nWrote rig metadata -> {args.meta}")


if __name__ == "__main__":
    main()
