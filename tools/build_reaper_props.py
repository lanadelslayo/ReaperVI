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

import collision_boxes

DEFAULT_VISE_DIR = r"G:\Game Modding\_tools\VISE"
PSK_PATH = r"G:\Game Modding\_me3_reaper_extract\umodel_out\BioD_Cat002_080Reapers\SkeletalMesh3\SovereignA_MDL.psk"
HARBINGER_PSK_PATH = r"G:\Game Modding\_me3_reaper_extract\umodel_out\BioD_End001_900Facility\SkeletalMesh3\HarbingerA_MDL.psk"
PSA_PATH = r"G:\Game Modding\_me3_reaper_extract\umodel_out\BioD_Cat002_080Reapers\AnimSet\BioAnimSetData_0.psa"
TEX_DIR = r"G:\Game Modding\_me3_reaper_extract\umodel_out\BioD_Cat002_080Reapers\Texture2D"
# ME3's Reaper beam textures (setup_reaper.py extract_me3_beam_textures): body/core noise and the dark smoke
BEAM_NOISE_PNG = r"G:\Game Modding\_me3_reaper_extract\umodel_out\SFXGame\Texture2D\fx_Fractal_05.png"
BEAM_SMOKE_PNG = r"G:\Game Modding\_me3_reaper_extract\umodel_out\Startup\Texture2D\Inky_Tile.png"
DONOR_DR = r"G:\Game Modding\_tools\donor\Prop_Am_Camera_Action_01a.#dr"
DONOR_TYP = r"G:\Game Modding\_tools\donor\am_electronics.#typ"
EMISSIVE_DONOR_DR = r"G:\Game Modding\_tools\donor\le_led_diode_02_red.#dr"
# 3904 B system + 4784 B graphics. (0xF3B/0x12C1, 3888 + 4800, was wrong: a system pointer leads to
# 0xF38, and the last index buffer ends at graphics 4784. That split crashed REQUEST_MODEL twice.)
EMISSIVE_DR_FLAGS = (0x00000F4B, 0x000012B1)  # shader 0xb755d549 (emissive, EmissiveMultiplier 628)
EMISSIVE_TEX_PARAM = 0x8E0D63EE
EMISSIVE_MULT_PARAM = 0x5EEBED48  # joaat("EmissiveMultiplier"); the donor's value is 628
# Self-lit beam: 220 m rods (the drawable writer keeps geometry within +-128 m of the origin)
BEAM_SEG_LEN_M = 220.0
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

TARGET_HEIGHT_M = 640.0
CREST_SPLIT_Z_M = 65.0          # local Z above Root where upper spire splits to reaper_sov_crest (at 320 m; scaled with --height)
CREST_ORIGIN_Z_ON_ROOT = 120.0  # local +Z origin offset of reaper_sov_crest relative to Root (at 320 m; scaled with --height)
# VISE drawable_write stores cluster centres on a 1/16 m grid in 12 bits: +-128 m from the model origin.
# Any part reaching further than this from its origin is split into sub-parts with their own origins.
CLUSTER_SAFE_M = 118.0
_SRC_DIR = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "src")

# Per-class build settings. Part names below are Sovereign's; other classes swap in their prefix.
CLASS_PROFILES = {
    "sovereign": {"prefix": "reaper_sov", "height": TARGET_HEIGHT_M, "gen_rs": "parts_gen.rs", "meta": "reaper_rig_meta.json"},
    "harbinger": {"prefix": "reaper_har", "height": 960.0, "gen_rs": "parts_har.rs", "meta": "reaper_har_meta.json"},
    # ME3 codex size; its own skeleton, animations and textures (tools/build_destroyer.py)
    "destroyer": {"prefix": "reaper_des", "height": 160.0, "gen_rs": "parts_des.rs", "meta": "reaper_des_meta.json",
                  "anims": "reaper_des_anims.bin"},
}

# Harbinger's beam muzzles and eyes in its raw mesh space (UE3 cm), from where BioWare placed the
# emitters on it in BioD_End001_900Facility.pcc (Emitter_HarbingerBeam{Left,Middle,Right} and six
# Reaper_eye_Harbringer): actor-relative world positions, which land 1-5 m off the front plate.
# Hand-placed pairs differ by a few metres side to side; averaged here. (x, |y|, z).
HARBINGER_BEAMS_CM = {"side": (21726.0, 2616.0, 40240.0), "middle": (21805.0, 0.0, 41730.0)}
HARBINGER_EYES_CM = [  # (position, BioWare's DrawScale)
    ((22273.0, 1321.0, 49083.0), 0.9),
    ((21402.0, 3833.0, 45871.0), 0.8),
    ((22120.0, 2355.0, 44706.0), 1.0),
]
HARBINGER_EYE_RADIUS_320 = 1.0   # x DrawScale; BioWare's glow sprite is 1500 cm across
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

def prepare_me3_diffuse_png(prefix: str, size: int, out_png: pathlib.Path, tex_dir: str | None = None,
                            lights: bool = True) -> pathlib.Path:
    """Prepare Sovereign's genuine 4K ME3 diffuse texture for RAGE9:
      - Preserves every BioWare armor seam, panel rivet, scorch mark, and copper hydraulic detail.
      - Gently lifts dark shadows so warship plating stays legible during night storm weather.
      - Composites Sovereign's Spec.B blue-violet emissive carapace light mask directly onto diffuse.
    """
    tex_dir = tex_dir or TEX_DIR
    diff = Image.open(os.path.join(tex_dir, f"{prefix}_Diff.png")).convert("RGB").resize((size, size), Image.LANCZOS)
    spec = Image.open(os.path.join(tex_dir, f"{prefix}_Spec.png")).convert("RGB").resize((size, size), Image.LANCZOS)

    # Gentle shadow lift & panel contrast boost (gamma 0.86 + 1.12 contrast)
    lut = [min(255, int(round(((i / 255.0) ** 0.86) * 255.0))) for i in range(256)]
    diff = diff.point(lut * 3)
    diff = ImageEnhance.Contrast(diff).enhance(1.12)
    diff = ImageEnhance.Brightness(diff).enhance(1.08)

    # Composite ME3 Spec.B emissive mask as iconic Reaper electric blue-violet hull lights
    dr, dg, db = diff.split()
    _, _, em = spec.split()
    em_px = em.tobytes()
    # The Destroyer's materials set no emissive colour (Emissive_color 0,0,0), so no lights there
    if lights and max(em_px) > 10:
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


def prepare_me3_normal_png(prefix: str, size: int, out_png: pathlib.Path, tex_dir: str | None = None) -> pathlib.Path:
    """Prepare Sovereign's genuine tangent-space ME3 normal map."""
    norm = Image.open(os.path.join(tex_dir or TEX_DIR, f"{prefix}_Norm.png")).convert("RGB").resize((size, size), Image.LANCZOS)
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


def generate_harbinger_eye_png(size: int, out_png: pathlib.Path) -> pathlib.Path:
    """Hot peach-white for Harbinger's self-lit eyes: in ME3 the amber glow (8, 3, 1) burns out to
    near white at the centre. The overlay adds the amber halo."""
    img = Image.new("RGB", (size, size), (255, 214, 160))
    out_png.parent.mkdir(parents=True, exist_ok=True)
    img.save(out_png)
    return out_png


def generate_beam_red_png(size: int, out_png: pathlib.Path) -> pathlib.Path:
    """Saturated crimson for the self-lit beam rod. Emissive output is this colour times
    EmissiveMultiplier, so the HDR core tone-maps towards hot pink-white while the bloom
    around it stays red."""
    # Darker crimson (was 255, 34, 46: read as a flat bright red in game, 2026-12-20)
    img = Image.new("RGB", (size, size), (178, 14, 24))
    out_png.parent.mkdir(parents=True, exist_ok=True)
    img.save(out_png)
    return out_png


def generate_beam_me3_png(size: int, out_png: pathlib.Path) -> pathlib.Path:
    """The beam rods' texture, baked from ME3's own beam (BioVFX_Crt_OCU.Particles.Reaper_Beam_Attack).

    ME3 draws its beam as stacked camera-facing strips: a red noise body (Rpr_Beam_01, 160 wide,
    HDR (10, 0.1, 0.1)), a narrower hot core (100 wide, (5, 1, 1) x 5) and dark inky smoke through
    the middle (Rpr_Beam_dark, 120 wide, translucent black), with glow and aura strips outside them.
    The rod is a cylinder that the plugin turns about its own axis so u = 0 always faces the camera,
    so this bakes the body, core and smoke across u as they'd be seen across the beam's width:
    u = 0 is its middle, u = 0.25 and 0.75 its edges (the back half is never seen). v runs along the
    beam; ME3's noise is stretched along it into streaks by the rod's UVs. The glow and aura outside
    the rod are drawn by the overlay. Falls back to the old flat crimson if the ME3 textures are
    missing."""
    out_png.parent.mkdir(parents=True, exist_ok=True)
    # Next to the other umodel exports (--tex-dir is umodel_out/<package>/Texture2D)
    root = pathlib.Path(TEX_DIR).parents[1]
    noise_png = root / "SFXGame" / "Texture2D" / "fx_Fractal_05.png"
    smoke_png = root / "Startup" / "Texture2D" / "Inky_Tile.png"
    if not (noise_png.is_file() and smoke_png.is_file()):
        noise_png, smoke_png = pathlib.Path(BEAM_NOISE_PNG), pathlib.Path(BEAM_SMOKE_PNG)
    if not (noise_png.is_file() and smoke_png.is_file()):
        print(f"  [WARN] ME3 beam textures missing ({noise_png}); beam rods stay flat crimson")
        return generate_beam_red_png(size, out_png)
    noise = Image.open(noise_png).convert("L").resize((size, size))
    smoke = Image.open(smoke_png).convert("L").resize((size, size))
    # A second noise sample, shifted, for the core so it doesn't simply follow the body
    core_noise = noise.transpose(Image.Transpose.FLIP_LEFT_RIGHT).transpose(Image.Transpose.FLIP_TOP_BOTTOM)
    nd, cd, sd = noise.load(), core_noise.load(), smoke.load()
    # Per column: x = how far across the beam's width this column is seen (0 middle, 1 edge)
    xs = []
    for i in range(size):
        phi = 2.0 * math.pi * ((i + 0.5) / size)
        x = abs(math.sin(phi)) if math.cos(phi) > 0 else 1.0
        xs.append(x)
    def prof(x, half, power):
        if x >= half:
            return 0.0
        return math.cos(x / half * math.pi * 0.5) ** power
    img = Image.new("RGB", (size, size))
    px = img.load()
    for i in range(size):
        x = xs[i]
        p_body = 0.25 + 0.75 * prof(x, 1.0, 1.4)   # the rod is the body's width: keep its rim lit
        p_core = prof(x, 0.625, 2.2)
        p_dark = prof(x, 0.75, 1.2)
        for j in range(size):
            n = nd[i, j] / 255.0
            c = cd[i, j] / 255.0
            # HDR sum of ME3's body and core layers (gains as in the study's rebuild)
            r = 10.0 * 0.35 * n * p_body + 5.0 * 2.0 * c * p_core
            g = 0.1 * 0.35 * n * p_body + 1.0 * 2.0 * c * p_core
            b = 0.1 * 0.35 * n * p_body + 1.0 * 2.0 * c * p_core
            k = 1.0 - 0.65 * (sd[i, j] / 255.0) * p_dark      # dark smoke through the core
            # Tonemap, then scale down: the emissive shader multiplies this by 628 and blooms it
            px[i, j] = tuple(int(255 * 0.82 * (1.0 - math.exp(-v * k))) for v in (r, g, b))
    img.save(out_png)
    return out_png


def build_dgtex_suite(out_dgtex_dir: pathlib.Path, work_png_dir: pathlib.Path, destroyer_tex: str | None = None) -> dict:
    """Encode the 7 custom textures into VISE 0.9.0 DGTX v2 (.dgtex) files for ttdb_props_1_3.ttpf.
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
    beam_png = generate_beam_red_png(1024, work_png_dir / "reaper_beam_red.png")
    beam_me3_png = generate_beam_me3_png(1024, work_png_dir / "reaper_beam_me3.png")

    har_eye_png = generate_harbinger_eye_png(1024, work_png_dir / "reaper_har_eye.png")

    specs = [
        ("body_diff",   "reaper_sov_body_diff",   body_diff_png, TPL_DIFF_2K, False),
        ("body_norm",   "reaper_sov_body_norm",   body_norm_png, TPL_NORM_1K, True),
        ("legs_diff",   "reaper_sov_legs_diff",   legs_diff_png, TPL_DIFF_2K, False),
        ("legs_norm",   "reaper_sov_legs_norm",   legs_norm_png, TPL_NORM_1K, True),
        ("molten_diff", "reaper_sov_molten_diff", molten_png,    TPL_DIFF_1K, False),
        ("beam_red",    "reaper_sov_beam_red",    beam_png,      TPL_DIFF_1K, False),
        ("beam_me3",    "reaper_beam_me3",        beam_me3_png,  TPL_DIFF_1K, False),
        ("har_eye",     "reaper_har_eye_amber",   har_eye_png,   TPL_DIFF_1K, False),
    ]
    if destroyer_tex:
        # The Destroyer's own (from its texture folder). Texture keys come from the names, so
        # adding these leaves the others unchanged.
        for g, prefix in (("shell", "Shell"), ("head", "Head"), ("leg", "Leg"), ("foot", "Foot")):
            d = prepare_me3_diffuse_png(f"RPR_BOS_{prefix}", 2048, work_png_dir / f"reaper_des_{g}_diff.png",
                                        tex_dir=destroyer_tex, lights=False)
            n = prepare_me3_normal_png(f"RPR_BOS_{prefix}", 1024, work_png_dir / f"reaper_des_{g}_norm.png",
                                       tex_dir=destroyer_tex)
            specs.append((f"des_{g}_diff", f"reaper_des_{g}_diff", d, TPL_DIFF_2K, False))
            specs.append((f"des_{g}_norm", f"reaper_des_{g}_norm", n, TPL_NORM_1K, True))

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


def make_solid(zdr_bytes: bytes, mesh_obj, name: str) -> bytes:
    """Replaces the donor's collision shapes with 16 boxes fitted to the mesh."""
    _, _, sf, _ = struct.unpack_from("<4I", zdr_bytes, 0)
    r = vzdr.Resource(zdr_bytes[rsc8.HEADER_SIZE:], sf & rsc8.SYSTEM_SIZE_MASK)
    ph = r.sp(0xC8)
    assert ph is not None, f"{name}: the donor has no collision composite"
    boxes = collision_boxes.fit_boxes([tuple(p) for p in mesh_obj.pos], [tuple(t) for t in mesh_obj.tris])
    collision_boxes.write_boxes(r.sys, ph, r.sp, boxes)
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
    zdr_bytes = make_solid(zdr_bytes, mesh_obj, name)
    _hdr = struct.unpack_from("<4I", zdr_bytes, 0)
    check_resource_pointers(zdr_bytes[16:], _hdr[2], _hdr[3], name)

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


def make_projector_core_mesh(radius: float = 3.6, outward: bool = False):
    """Blazing molten-metal projector aperture seated in each underside FrontClav cannon.
    Without `outward` the faces point inwards, so the game culls the near side and only the overlay's
    orb is seen. Sovereign keeps that (its look is approved); Harbinger's glows need `outward`."""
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
    if outward:
        m.tris = [(a, c, b) for a, b, c in m.tris]
    return m


def make_harbinger_eyes_mesh(eyes):
    """Harbinger's six eyes as one self-lit mesh: a ball per `(centre, radius)`."""
    m = vmesh.Mesh()
    for (cx, cy, cz), radius in eyes:
        ball = make_projector_core_mesh(radius=radius, outward=True)
        base = len(m.pos)
        for p, n, uv in zip(ball.pos, ball.nrm, ball.uv):
            m.vert((cx + p[0], cy + p[1], cz + p[2]), n, uv)
        m.tris.extend((a + base, b + base, c + base) for a, b, c in ball.tris)
    return m


def check_resource_pointers(data: bytes, sys_flags: int, gfx_flags: int, label: str):
    """Every system pointer must land inside the system part and every graphics pointer inside the
    graphics part; a wrong section split leaves one dangling, and the game crashes loading it."""
    sys_size = sys_flags & rsc8.SYSTEM_SIZE_MASK
    gfx_size = len(data) - sys_size
    for o in range(0, sys_size - 7, 8):
        p = struct.unpack_from("<Q", data, o)[0]
        # Only values just past a part's end: other words in that range are data (floats, hashes)
        if sys_size <= p - 0x50000000 < sys_size + 0x10000:
            raise SystemExit(f"{label}: system pointer at {o:#x} leads past the system part ({p - 0x50000000:#x} >= {sys_size:#x})")
        if gfx_size <= p - 0x60000000 < gfx_size + 0x10000:
            raise SystemExit(f"{label}: graphics pointer at {o:#x} leads past the graphics part")


def load_emissive_donor(path: str) -> bytes:
    """Reads le_led_diode_02_red.#dr (3904 B system + 4784 B graphics; see EMISSIVE_DR_FLAGS)."""
    raw = open(path, "rb").read()
    if len(raw) != (EMISSIVE_DR_FLAGS[0] & rsc8.SYSTEM_SIZE_MASK) + (EMISSIVE_DR_FLAGS[1] & rsc8.GRAPHICS_SIZE_MASK):
        raise SystemExit(f"{path}: {len(raw)} bytes, not the expected system + graphics size")
    check_resource_pointers(raw, EMISSIVE_DR_FLAGS[0], EMISSIVE_DR_FLAGS[1], "emissive donor")
    return raw


def set_emissive_multiplier(zdr_bytes: bytes, sys_flags: int, value: float) -> bytes:
    """Sets shader 0's EmissiveMultiplier (number block at shader+8, values after an 8-byte head)
    in a finished .zdr (16-byte resource header, then system and graphics parts)."""
    head = zdr_bytes[:16]
    sys_size = struct.unpack_from("<I", head, 8)[0] & rsc8.SYSTEM_SIZE_MASK
    r = vzdr.Resource(zdr_bytes[16:], sys_size)
    d = vzdr.Drawable(r)
    sh = r.sp(r.sp(d.group + 16))
    info, block = r.sp(sh + 32), r.sp(sh + 8)
    for p in range(r.sys[info + 4]):
        name, desc = struct.unpack_from("<II", r.sys, info + 8 + p * 8)
        if name == EMISSIVE_MULT_PARAM and desc & 3 == 3:
            at = block + 8 + ((desc >> 8) & 0x3FFF)
            old = struct.unpack_from("<f", r.sys, at)[0]
            struct.pack_into("<f", r.sys, at, value)
            print(f"  EmissiveMultiplier {old:g} -> {value:g}")
            return head + bytes(r.sys) + bytes(r.gfx)
    raise SystemExit("EmissiveMultiplier not found in the emissive donor's shader 0")


def export_emissive_mesh_to_rage(mesh_obj, name: str, out_stream_dir: str,
                                 emissive_donor_dr: bytes, donor_typ: bytes,
                                 emissive_tex: dict, lod_dist: float = 8000.0,
                                 emissive_mult: float | None = None):
    """Export a self-lit prop on le_led_diode_02_red.#dr's emissive shader 0xb755d549: scene
    lighting and weather don't darken it, and its HDR output blooms. `emissive_donor_dr` must
    come from load_emissive_donor()."""
    lo, hi = mesh_obj.bounds()
    max_ext = max(max(abs(lo[k]), abs(hi[k])) for k in range(3))
    print(f"  [{name:18s}] (EMISSIVE) verts={len(mesh_obj.pos):5d} tris={len(mesh_obj.tris):5d} lo={[round(x,1) for x in lo]} hi={[round(x,1) for x in hi]} max={max_ext:.1f}m")
    assert max_ext < 126.0, f"{name} exceeds RAGE9 128m cluster cell limit ({max_ext:.1f}m)!"

    # A one-geometry model has no per-geometry box after its model box: the geometry's
    # description follows right away (checked: ball + 32 == g.desc), so don't write one there.
    orig_wb = drawable_write.write_box
    r_chk = vzdr.Resource(emissive_donor_dr, EMISSIVE_DR_FLAGS[0] & rsc8.SYSTEM_SIZE_MASK)
    dr_chk = vzdr.Drawable(r_chk)
    single_geom_balls = {
        r_chk.sp(m.at + 24)
        for lod in dr_chk.lods if lod
        for m in lod if len(m.geometries) == 1
    }

    def _wb_safe(sys_, at, b_lo, b_hi):
        if (at - 32) in single_geom_balls:
            return  # do NOT overwrite g.desc immediately following single-geometry model AABB!
        orig_wb(sys_, at, b_lo, b_hi)

    sym_extent = max(110.0, max_ext * 1.65)
    drawable_write.write_box = _wb_safe
    try:
        zdr_bytes = drawable_write.transplant(
            emissive_donor_dr, EMISSIVE_DR_FLAGS[0], EMISSIVE_DR_FLAGS[1],
            [[(0, mesh_obj)]], 0, [2400.0, 4200.0, 6200.0, 9998.0],
        )
    finally:
        drawable_write.write_box = orig_wb
    # Point BOTH DiffuseTex and EmissiveTex at our molten-tinted crimson laser texture!
    zdr_bytes = zdr_slots.patch_slots(zdr_bytes, {
        drawable_write.DIFFUSE_TEX: (emissive_tex["key"], emissive_tex["name_hash"]),
        EMISSIVE_TEX_PARAM:         (emissive_tex["key"], emissive_tex["name_hash"]),
    })
    if emissive_mult is not None:
        zdr_bytes = set_emissive_multiplier(zdr_bytes, EMISSIVE_DR_FLAGS[0], emissive_mult)
    hdr = struct.unpack_from("<4I", zdr_bytes, 0)
    check_resource_pointers(zdr_bytes[16:], hdr[2], hdr[3], name)
    zdr_bytes = inflate_all_drawable_bounds(zdr_bytes, sym_extent)
    _hdr = struct.unpack_from("<4I", zdr_bytes, 0)
    check_resource_pointers(zdr_bytes[16:], _hdr[2], _hdr[3], name)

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
    """A straight self-lit rod for the beam: 16 sides, 4 rings, the length along +Y, centred.

    u runs round the rod (0 at local +X, which the plugin keeps facing the camera), v along it.
    The texture (`generate_beam_me3_png`) repeats every 30 radii along the rod, which stretches
    ME3's noise into long streaks as in its beam. A seam column of vertices at u = 1 keeps the last
    strip from sampling the whole texture backwards.
    """
    half = length * 0.5
    m = vmesh.Mesh()
    rings = 4
    segs = 16
    v_span = length / (30.0 * radius)
    for ri in range(rings + 1):
        t = ri / rings
        y = -half + t * length
        r = radius
        for s in range(segs + 1):
            a = math.tau * s / segs
            nx, nz = math.cos(a), math.sin(a)
            m.vert((r * nx, y, r * nz), (nx, 0.0, nz), (s / segs, t * v_span))
    row = segs + 1
    for ri in range(rings):
        for s in range(segs):
            a0 = ri * row + s
            a1 = ri * row + s + 1
            b0 = (ri + 1) * row + s
            b1 = (ri + 1) * row + s + 1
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


# Projector barrels on FrontClav (FrontClav-local RAGE metres at 320 m; scaled with --height).
# Measured from the mesh (2026-12-20): behind t = 0 along the axis the clavicle body is 4-8 m in
# radius; from t ~ 0.5 the barrel runs ~7 m at r 1.1-1.75 m to its muzzle ring. Faces wholly in
# the barrel become their own aimable parts, pivoted on the axis at the cut.
BARREL_ROOT_320 = (7.11, -6.58, -14.61)     # x is mirrored per side (L = -x)
BARREL_TOWARD_320 = (7.47, -3.01, -19.97)   # a point further along the axis
BARREL_CUT_T_320 = 0.6
BARREL_MAX_T_320 = 9.0
BARREL_MAX_R_320 = 2.6
# Each side's FrontClav island is a jointed arm: a mount on the body, a hinge disc on its outboard
# side, then a collar, lower arm and the barrel. The aimable part is everything from the collar
# down (rendered and checked 2026-12-20): FrontClav-local z below ARM_CUT_Z, and either inboard of
# ARM_DISC_X (|x|) or below the disc (z below ARM_DISC_BOTTOM_Z). Only the piece joined to the
# barrel tip is kept. Values at 320 m.
ARM_CUT_Z_320 = -9.3
ARM_DISC_X_320 = 8.3
ARM_DISC_BOTTOM_Z_320 = -12.5
ARM_MIN_X_320 = 2.0   # keeps the centre island out

LEG_PARTS = {
    "reaper_sov_fc_up", "reaper_sov_fc_lo", "reaper_sov_fl_up", "reaper_sov_fl_lo",
    "reaper_sov_fr_up", "reaper_sov_fr_lo", "reaper_sov_bl_up", "reaper_sov_bl_mid",
    "reaper_sov_bl_lo", "reaper_sov_br_up", "reaper_sov_br_mid", "reaper_sov_br_lo",
}
CAPSULES_PER_LEG_PART = 4
CAPSULE_RADIUS_PCT = 0.92


def fit_capsules(verts, k: int = CAPSULES_PER_LEG_PART, pct: float = CAPSULE_RADIUS_PCT):
    """Fits a chain of `k` capsules to a (curved) leg mesh: nodes follow the centroid of the
    vertices in bands along the principal axis, so arched legs are traced instead of being cut
    across by one straight joint-to-joint capsule. Radius = `pct` quantile of the band's vertex
    distances to its segment. Returns [(a, b, r)] in the part's model frame."""
    n = len(verts)
    c = [sum(v[i] for v in verts) / n for i in range(3)]
    cov = [[sum((v[i] - c[i]) * (v[j] - c[j]) for v in verts) / n for j in range(3)] for i in range(3)]
    ax = [0.3, 0.4, 1.0]
    for _ in range(64):
        w = [sum(cov[i][j] * ax[j] for j in range(3)) for i in range(3)]
        l = math.sqrt(sum(x * x for x in w)) or 1.0
        ax = [x / l for x in w]
    proj = [sum((v[i] - c[i]) * ax[i] for i in range(3)) for v in verts]
    lo, hi = min(proj), max(proj)
    band = (hi - lo) / k

    def centroid_near(t, half):
        sel = [v for v, q in zip(verts, proj) if abs(q - t) <= half]
        if not sel:
            return [c[i] + ax[i] * t for i in range(3)]
        return [sum(v[i] for v in sel) / len(sel) for i in range(3)]

    nodes = [centroid_near(lo + band * i, band * 0.5) for i in range(k + 1)]

    def dist_to_seg(p, a, b):
        ab = [b[i] - a[i] for i in range(3)]
        ap = [p[i] - a[i] for i in range(3)]
        d2 = sum(x * x for x in ab) or 1e-9
        t = max(0.0, min(1.0, sum(ap[i] * ab[i] for i in range(3)) / d2))
        return math.sqrt(sum((p[i] - (a[i] + ab[i] * t)) ** 2 for i in range(3)))

    caps = []
    for i in range(k):
        e0, e1 = lo + band * i, lo + band * (i + 1)
        sel = [v for v, q in zip(verts, proj) if e0 - 1e-6 <= q <= e1 + 1e-6]
        ds = sorted(dist_to_seg(v, nodes[i], nodes[i + 1]) for v in sel) or [1.0]
        r = ds[min(len(ds) - 1, int(len(ds) * pct))]
        caps.append((nodes[i], nodes[i + 1], max(r, 0.5)))
    return caps


def write_parts_gen_rs(path: str, cls: str, height_m: float, parts: list, core: tuple, beam: tuple, capsules: list,
                       guns: list, eyes: list, beam_seg_len_m: float = BEAM_SEG_LEN_M):
    """Writes src/parts_gen.rs (Sovereign) or src/parts_har.rs (Harbinger): the parts this build
    produced, in spawn order, its guns and its leg capsules, for the Rust rig (types: src/model.rs)."""
    def vec(v, d):
        return "[" + ", ".join(f"{c:.{d}f}" for c in v) + "]"

    lines = [
        f"//! Generated by `tools/build_reaper_props.py --class {cls} --height {height_m:g}`. Do not edit by hand:",
        "//! rebuild the assets instead. Body parts in spawn order, each driven by one pose bone",
        "//! (`pose_idx`, 0 = Root) with its model origin at `origin` in that bone's frame (RAGE m).",
        "",
        "use crate::model::{BodyPart, GunMount, LegCapsule, ReaperModel};",
        "",
        "pub static MODEL: ReaperModel = ReaperModel {",
        f"    height_m: {height_m:.1f},",
        f'    core_name: "{core[0]}",',
        f"    core_hash: 0x{core[1]:016X},",
        f'    beam_name: "{beam[0]}",',
        f"    beam_hash: 0x{beam[1]:016X},",
        f"    beam_seg_len_m: {beam_seg_len_m:.1f},",
        "    body_parts: &BODY_PARTS,",
        "    guns: &GUNS,",
        "    leg_capsules: &LEG_CAPSULES,",
        "    eyes: &EYES,",
        "};",
        "",
        f"static BODY_PARTS: [BodyPart; {len(parts)}] = [",
    ]
    for name, h, pidx, o in parts:
        lines.append(f'    BodyPart {{ name: "{name}", model_hash: 0x{h:016X}, pose_idx: {pidx}, origin: {vec(o, 3)} }},')
    lines += [
        "];",
        "",
        "/// `part` is the aimable arm's index in BODY_PARTS (None: a fixed muzzle). Pivot, rest axis (unit)",
        "/// and muzzle (beam origin) are in the frame of pose bone `pose_idx`.",
        f"static GUNS: [GunMount; {len(guns)}] = [",
    ]
    for g in guns:
        part = "None" if g["index"] is None else f"Some({g['index']})"
        lines.append(f"    GunMount {{ part: {part}, pose_idx: {g['pose_idx']}, pivot: {vec(g['pivot'], 3)}, "
                     f"axis: {vec(g['axis'], 4)}, muzzle: {vec(g['muzzle'], 3)} }},")
    lines += [
        "];",
        "",
        "/// Capsules fitted to the leg meshes, in the frame of pose bone `pose_idx`.",
        f"static LEG_CAPSULES: [LegCapsule; {len(capsules)}] = [",
    ]
    for pidx, a, b, r in capsules:
        lines.append(f"    LegCapsule {{ pose_idx: {pidx}, a: {vec(a, 2)}, b: {vec(b, 2)}, r: {r:.2f} }},")
    lines += [
        "];",
        "",
        "/// Always-lit eyes (Root frame, m), for the overlay's lens streaks. The glowing balls are a body part.",
        f"static EYES: [[f32; 3]; {len(eyes)}] = [{', '.join(vec(e, 3) for e in eyes)}];",
    ]
    with open(path, "w", encoding="utf-8", newline="\n") as f:
        f.write("\n".join(lines) + "\n")
    print(f"Wrote Rust part table -> {path} ({len(parts)} body parts, {len(guns)} guns, {len(capsules)} leg capsules)")


def main():
    global PSK_PATH, PSA_PATH, TEX_DIR, DONOR_DR, DONOR_TYP, STOCK_POOL_1_3, EMISSIVE_DONOR_DR

    repo_root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    ap = argparse.ArgumentParser(description="Build one Reaper class's RAGE9 props, the .dgtex textures, and its Rust part table (Sovereign also writes the shared animations)")
    ap.add_argument("--class", dest="cls", choices=sorted(CLASS_PROFILES), default="sovereign")
    ap.add_argument("--vise-dir", default=DEFAULT_VISE_DIR, help="Path to local VISE repo clone")
    ap.add_argument("--psk", default=None, help="Path to extracted SovereignA_MDL.psk or HarbingerA_MDL.psk")
    ap.add_argument("--psa", default=PSA_PATH, help="Path to extracted BioAnimSetData_0.psa")
    ap.add_argument("--tex-dir", default=TEX_DIR, help="Directory with extracted SovereignA_*_{Diff,Norm,Spec}.png")
    ap.add_argument("--donor-dr", default=DONOR_DR, help="Path to extracted Prop_Am_Camera_Action_01a.#dr")
    ap.add_argument("--donor-typ", default=DONOR_TYP, help="Path to extracted am_electronics.#typ")
    ap.add_argument("--emissive-donor", default=EMISSIVE_DONOR_DR,
                    help="Path to extracted le_led_diode_02_red.#dr (self-lit shader for the beams and projector cores)")
    ap.add_argument("--stock-pool", default=STOCK_POOL_1_3, help="Path to GTA VI data/ttdb/props/ttdb_props_1_3.ttpf")
    ap.add_argument("--height", type=float, default=None, help="Height in metres (default: Sovereign 640, Harbinger 960, Destroyer 160)")
    ap.add_argument("--out", default=r"G:\Game Modding\_me3_reaper_extract\rage9_stream")
    ap.add_argument("--dgtex-out", default=r"G:\Game Modding\_me3_reaper_extract\dgtex_out")
    ap.add_argument("--meta", default=None)
    ap.add_argument("--anims", default=os.path.join(repo_root, "src", "reaper_anims.bin"))
    ap.add_argument("--destroyer-dir", default=None,
                    help="Destroyer only: umodel output folder holding BioD_Gth002_999Reaper and BioD_Kro002_875Reaper")
    args = ap.parse_args()

    profile = CLASS_PROFILES[args.cls]
    harbinger = args.cls == "harbinger"
    args.height = args.height or profile["height"]
    args.meta = args.meta or os.path.join(repo_root, profile["meta"])
    if args.cls == "destroyer":
        DONOR_DR, DONOR_TYP, EMISSIVE_DONOR_DR = args.donor_dr, args.donor_typ, args.emissive_donor
        STOCK_POOL_1_3 = args.stock_pool
        load_vise_modules(args.vise_dir)
        import build_destroyer
        build_destroyer.build(args, sys.modules[__name__], profile)
        return
    PSK_PATH = args.psk or (HARBINGER_PSK_PATH if harbinger else PSK_PATH)
    PSA_PATH = args.psa
    TEX_DIR = args.tex_dir
    DONOR_DR = args.donor_dr
    DONOR_TYP = args.donor_typ
    EMISSIVE_DONOR_DR = args.emissive_donor
    STOCK_POOL_1_3 = args.stock_pool
    load_vise_modules(args.vise_dir)

    pts, wedges, faces, bones, rwp, rwr, best_w = parse_psk(PSK_PATH)
    bone_names = [b[0] for b in bones]
    bone_idx = {b[0]: i for i, b in enumerate(bones)}

    z_min = min(p[2] for p in pts)
    z_max = max(p[2] for p in pts)
    scale = args.height / (z_max - z_min)
    print(f"Raw {args.cls} Z=[{z_min:.1f}, {z_max:.1f}] -> scale={scale:.6f} -> {args.height:.1f} m tall")

    # 1. Build genuine ME3 + molten-metal .dgtex textures first so we get their hashed keys/nameHashes
    dgtex_map = build_dgtex_suite(
        pathlib.Path(args.dgtex_out),
        pathlib.Path(args.dgtex_out) / "_png_work",
    )

    # 2. Bake BioWare animations at target height. Harbinger's skeleton is Sovereign's without the
    # front leg (same bone names and rest pose), so the plugin plays Sovereign's bake scaled up.
    if harbinger:
        psa_data, ko, bn_cnt, abone_map, seqs = parse_psa(PSA_PATH)
        idle0_wp, idle0_wr = eval_psa_fk(psa_data, ko, bn_cnt, abone_map, bones, seqs["SOV_Idle"]["first"])
        avg_walk_vel = 0.0
    else:
        idle0_wp, idle0_wr, _, avg_walk_vel = bake_bioware_animations(bones, rwp, rwr, bone_idx, scale, args.height, args.anims)

    def out_name(name: str) -> str:
        return name.replace("reaper_sov", profile["prefix"], 1)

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
    hscale = args.height / 320.0
    crest_split_z_m = CREST_SPLIT_Z_M * hscale
    crest_origin_z = CREST_ORIGIN_Z_ON_ROOT * hscale
    all_body_names = [
        ("reaper_sov_hull",    "Root",       (0.0, 0.0, 0.0),                     "body"),
        ("reaper_sov_crest",   "Root",       (0.0, 0.0, crest_origin_z),          "body"),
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
    all_pose_names = [(name, bone) for name, bone, _, _ in all_body_names]  # pose indices: every class shares them
    all_body_names = [b for b in all_body_names if b[1] in bone_idx]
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
            if avg_z_m > crest_split_z_m:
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
        "crest_origin_on_root_m": [0.0, 0.0, crest_origin_z],
        "dgtex": {k: {"name": v["name"], "key": f"0x{v['key']:016X}", "size": v["size"], "format": v["format"]} for k, v in dgtex_map.items()},
        "parts": {},
    }

    print(f"\nBuilding ME3-textured non-culling {args.height:.0f} m RAGE9 body props (.zdr/.ztyp):")
    # Body parts in spawn order for src/parts_gen.rs: (name, mm3_64, pose index, origin on the bone (RAGE))
    gen_parts = []
    gen_capsules = []
    gen_projectors = {}
    pose_of_part = {}
    next_pose = 1
    for part_name, drive_bone in all_pose_names:
        if drive_bone == "Root":
            pose_of_part[part_name] = 0
        else:
            pose_of_part[part_name] = next_pose
            next_pose += 1
    # The aimable barrels ride FrontClav's pose bone (no pose index of their own)
    pose_of_part["reaper_sov_proj_l"] = pose_of_part["reaper_sov_fc_clav"]
    pose_of_part["reaper_sov_proj_r"] = pose_of_part["reaper_sov_fc_clav"]

    def split_for_clusters(tris_rec, origin, depth=0):
        """Splits a part whose vertices reach beyond CLUSTER_SAFE_M from `origin` along its longest
        axis (by triangle centroid), giving each half its own origin at its bounding-box centre."""
        pts_ = [v[0] for t in tris_rec for v in t]
        lo = [min(q[k] for q in pts_) for k in range(3)]
        hi = [max(q[k] for q in pts_) for k in range(3)]
        reach = max(max(abs(lo[k] - origin[k]), abs(hi[k] - origin[k])) for k in range(3))
        if reach <= CLUSTER_SAFE_M or depth >= 3 or len(tris_rec) < 2:
            return [(tris_rec, origin)]
        ax = max(range(3), key=lambda k: hi[k] - lo[k])
        mid = (lo[ax] + hi[ax]) * 0.5
        halves = [[], []]
        for t in tris_rec:
            c = (t[0][0][ax] + t[1][0][ax] + t[2][0][ax]) / 3.0
            halves[0 if c < mid else 1].append(t)
        out = []
        for h in halves:
            if not h:
                continue
            hp = [v[0] for t in h for v in t]
            centre = tuple(round((min(q[k] for q in hp) + max(q[k] for q in hp)) * 0.5, 3) for k in range(3))
            out.extend(split_for_clusters(h, centre, depth + 1))
        return out

    def split_projector_barrels(tris_rec, hscale, out):
        """Moves each projector arm (collar, lower arm and barrel; see ARM_*) out of FrontClav into
        its own part, reaper_sov_proj_l / _r, with origin = pivot at the top of the collar. Fills
        `out` with each side's pivot, the barrel's unit axis and the muzzle (barrel tip + 0.5 m x
        scale) in the bone frame."""
        keep = []
        barrels = {"L": [], "R": []}
        geo = {}
        for side, sg in (("L", -1.0), ("R", 1.0)):
            root = (sg * BARREL_ROOT_320[0] * hscale, BARREL_ROOT_320[1] * hscale, BARREL_ROOT_320[2] * hscale)
            tow = (sg * BARREL_TOWARD_320[0] * hscale, BARREL_TOWARD_320[1] * hscale, BARREL_TOWARD_320[2] * hscale)
            ax = [tow[k] - root[k] for k in range(3)]
            l = math.sqrt(sum(x * x for x in ax))
            geo[side] = (root, [x / l for x in ax])

        def in_barrel(p, side):
            root, ax = geo[side]
            d = [p[k] - root[k] for k in range(3)]
            t = sum(d[k] * ax[k] for k in range(3))
            r = math.sqrt(max(0.0, sum(x * x for x in d) - t * t))
            return (BARREL_CUT_T_320 * hscale <= t <= BARREL_MAX_T_320 * hscale
                    and r <= BARREL_MAX_R_320 * hscale), t

        def in_arm(p, side):
            x = p[0] if side == "R" else -p[0]
            return (x > ARM_MIN_X_320 * hscale and p[2] < ARM_CUT_Z_320 * hscale
                    and (x < ARM_DISC_X_320 * hscale or p[2] < ARM_DISC_BOTTOM_Z_320 * hscale))

        cand = {"L": [], "R": []}
        for i, rec in enumerate(tris_rec):
            for side in "LR":
                if all(in_arm(v[0], side) for v in rec):
                    cand[side].append(i)
                    break
        taken = set()
        for side in "LR":
            # keep only the piece joined (through shared mesh points) to the barrel tip
            par = {}

            def find(x):
                while par.setdefault(x, x) != x:
                    par[x] = par[par[x]]
                    x = par[x]
                return x

            for i in cand[side]:
                ks = [v[2][0] for v in tris_rec[i]]
                for k in ks[1:]:
                    par[find(k)] = find(ks[0])
            tip = min(cand[side], key=lambda i: min(v[0][2] for v in tris_rec[i]))
            comp = find(tris_rec[tip][0][2][0])
            for i in cand[side]:
                if find(tris_rec[i][0][2][0]) == comp:
                    barrels[side].append(tris_rec[i])
                    taken.add(i)
        keep = [rec for i, rec in enumerate(tris_rec) if i not in taken]
        result = [("reaper_sov_fc_clav", keep, (0.0, 0.0, 0.0))]
        for side in "LR":
            root, ax = geo[side]
            tmax = max(in_barrel(v[0], side)[1] for rec in barrels[side] for v in rec if in_barrel(v[0], side)[0])
            # pivot: centre of the collar's top (the arm's points within 0.6 m x scale of its top)
            arm_pts = [v[0] for rec in barrels[side] for v in rec]
            ztop = max(p[2] for p in arm_pts)
            top = [p for p in arm_pts if p[2] > ztop - 0.6 * hscale]
            pivot = tuple(round(sum(p[k] for p in top) / len(top), 3) for k in range(3))
            muzzle = [root[k] + ax[k] * (tmax + 0.5 * hscale) for k in range(3)]
            name = f"reaper_sov_proj_{side.lower()}"
            out[side] = {"pivot": list(pivot), "axis": ax, "muzzle": muzzle, "index": None}
            gen_projectors_index_of[name] = side
            reach = math.sqrt(sum((muzzle[k] - pivot[k]) ** 2 for k in range(3)))
            print(f"  [{name}] {len(barrels[side])} tris from fc_clav, pivot {[round(c, 2) for c in pivot]}, muzzle {reach:.1f} m from pivot")
            result.append((name, barrels[side], pivot))
        return result

    gen_projectors_index_of = {}

    def export_body_part(part_name, drive_bone, tris_rec, part_origin, tex_group):
        """Exports one rigid body part (split for the cluster limit if needed) and records it
        for parts_gen.rs; leg parts also get their fitted capsules."""
        subs = split_for_clusters(tris_rec, tuple(part_origin))
        if len(subs) > 1:
            print(f"  [{part_name}] reaches past {CLUSTER_SAFE_M:.0f} m from its origin: split into {len(subs)} sub-parts")
        for si, (sub_tris, origin) in enumerate(subs):
            sub_name = out_name(part_name if si == 0 else f"{part_name}_{chr(ord('b') + si - 1)}")
            vmap = {}
            local_verts, local_uvs, local_tris = [], [], []
            for rec in sub_tris:
                tri = []
                for vr, uv, key in rec:
                    if key not in vmap:
                        vmap[key] = len(local_verts)
                        local_verts.append((vr[0] - origin[0], vr[1] - origin[1], vr[2] - origin[2]))
                        local_uvs.append(uv)
                    tri.append(vmap[key])
                local_tris.append(tuple(tri))

            mesh_obj = build_textured_warship_mesh(local_verts, local_uvs, local_tris)
            diff_tex = dgtex_map["body_diff"] if tex_group == "body" else dgtex_map["legs_diff"]
            norm_tex = dgtex_map["body_norm"] if tex_group == "body" else dgtex_map["legs_norm"]
            info = export_mesh_to_rage(mesh_obj, sub_name, args.out, donor_dr, donor_typ, diff_tex=diff_tex, norm_tex=norm_tex)
            info["drive_bone"] = drive_bone
            info["tex_group"] = tex_group
            info["origin_on_bone_m"] = [round(c, 3) for c in origin]
            meta["parts"][sub_name] = info
            gen_parts.append((sub_name, mm3_64(sub_name), pose_of_part[part_name], origin))
            if part_name in gen_projectors_index_of:
                gen_projectors[gen_projectors_index_of[part_name]]["index"] = len(gen_parts) - 1
            if part_name in LEG_PARTS and len(subs) > 1 and si == 0:
                # Split leg: fit the capsules to the whole part, in the bone frame
                whole = list({key: vr for rec in tris_rec for vr, _, key in rec}.values())
                gen_capsules.extend((pose_of_part[part_name], a, b, r) for a, b, r in fit_capsules(whole))
            if part_name in LEG_PARTS and len(subs) == 1:
                for a, b, r in fit_capsules(local_verts):
                    # back into the bone frame (the part's origin offset is zero for unsplit legs)
                    a = [a[k] + origin[k] for k in range(3)]
                    b = [b[k] + origin[k] for k in range(3)]
                    gen_capsules.append((pose_of_part[part_name], a, b, r))



    for part_name, drive_bone, origin_off_rage, tex_group in all_body_names:
        orig_cm = rwp[bone_idx[drive_bone]]
        src_pts = hull_static_pts if drive_bone == "Root" else pts
        # Triangles with bone-relative RAGE positions (before any origin offset)
        tris_rec = []
        for w0, w1, w2, mat in part_faces[part_name]:
            rec = []
            for wi in (w0, w2, w1):  # RAGE winding
                pidx, u, v, _ = wedges[wi]
                p = src_pts[pidx]
                d_ue3 = ((p[0] - orig_cm[0]) * scale, (p[1] - orig_cm[1]) * scale, (p[2] - orig_cm[2]) * scale)
                rec.append((ue3_to_rage_vec(d_ue3), (u, v), (pidx, round(u, 4), round(v, 4))))
            tris_rec.append(rec)

        export_list = [(part_name, tris_rec, tuple(origin_off_rage))]
        if part_name == "reaper_sov_fc_clav":
            export_list = split_projector_barrels(tris_rec, hscale, gen_projectors)

        for part_name, tris_rec, part_origin in export_list:
            export_body_part(part_name, drive_bone, tris_rec, part_origin, tex_group)

    if not harbinger:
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

    if harbinger:
        # Three fixed muzzles on the front plate, riding Root: [left, middle, right]
        def on_root(cm):
            return ue3_to_rage_vec(tuple((cm[k] - rwp[root_bi][k]) * scale for k in range(3)))

        sx, sy, sz = HARBINGER_BEAMS_CM["side"]
        for key, cm in (("L", (sx, sy, sz)), ("M", HARBINGER_BEAMS_CM["middle"]), ("R", (sx, -sy, sz))):
            m = on_root(cm)
            gen_projectors[key] = {"pivot": m, "axis": (0.0, 1.0, 0.0), "muzzle": m, "index": None}
        eyes = [((x, sg * y, z), sc) for (x, y, z), sc in HARBINGER_EYES_CM for sg in (1.0, -1.0)]
        at = [(on_root(cm), HARBINGER_EYE_RADIUS_320 * hscale * sc) for cm, sc in eyes]
        centre = tuple(round(sum(p[k] for p, _ in at) / len(at), 3) for k in range(3))
        eye_points = [p for p, _ in at]
        harbinger_eyes = ([(tuple(p[k] - centre[k] for k in range(3)), r) for p, r in at], centre)
        meta["guns_on_root_m"] = {k: [round(c, 3) for c in g["muzzle"]] for k, g in gen_projectors.items()}
        print(f"\nHarbinger's guns (Root-local): {meta['guns_on_root_m']}")

    # Projector glow and beam rods are self-lit (emissive shader): no scene lighting or weather
    emissive_dr = load_emissive_donor(EMISSIVE_DONOR_DR)
    eye_mesh = make_projector_core_mesh(radius=1.85 * (args.height / 320.0), outward=harbinger)
    if harbinger:
        # Always lit, so they're an ordinary body part on Root
        eyes_name = "reaper_har_eyes"
        meta["parts"][eyes_name] = export_emissive_mesh_to_rage(
            make_harbinger_eyes_mesh(harbinger_eyes[0]), eyes_name, args.out, emissive_dr, donor_typ,
            emissive_tex=dgtex_map["har_eye"],
        )
        gen_parts.append((eyes_name, mm3_64(eyes_name), 0, harbinger_eyes[1]))

    core_name, beam_name = out_name("reaper_sov_eye"), out_name("reaper_sov_beam")
    if harbinger:
        core_name = "reaper_har_core"  # "eye" would read as its eyes
    meta["parts"][core_name] = export_emissive_mesh_to_rage(
        eye_mesh, core_name, args.out, emissive_dr, donor_typ,
        emissive_tex=dgtex_map["molten_diff"],
    )

    beam_mesh = make_molten_beam_mesh(length=BEAM_SEG_LEN_M, radius=0.7 * (args.height / 320.0))
    meta["parts"][beam_name] = export_emissive_mesh_to_rage(
        beam_mesh, beam_name, args.out, emissive_dr, donor_typ,
        emissive_tex=dgtex_map["beam_me3"],
    )
    meta["beam_segment_length_m"] = BEAM_SEG_LEN_M

    os.makedirs(os.path.dirname(args.meta), exist_ok=True)
    with open(args.meta, "w", encoding="utf-8") as f:
        json.dump(meta, f, indent=2)
    fc_pose = pose_of_part["reaper_sov_fc_clav"]
    guns = [dict(g, pose_idx=0 if harbinger else fc_pose) for g in (gen_projectors[k] for k in ("LMR" if harbinger else "LR"))]
    write_parts_gen_rs(os.path.join(_SRC_DIR, profile["gen_rs"]), args.cls, args.height, gen_parts,
                       (core_name, mm3_64(core_name)), (beam_name, mm3_64(beam_name)), gen_capsules, guns,
                       eye_points if harbinger else [])
    print(f"\nWrote rig metadata -> {args.meta}")


if __name__ == "__main__":
    main()
