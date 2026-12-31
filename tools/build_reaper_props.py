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

# Where setup_reaper.py puts things in this folder. It passes every path itself, so these are only for running
# this file by hand after it. No path here may name a drive: they are on somebody else's PC.
_REPO = pathlib.Path(__file__).resolve().parents[1]
_UMODEL_OUT = _REPO / ".work" / "umodel_out"
_DONORS = _REPO / ".work" / "donor"
DEFAULT_VISE_DIR = str(_REPO / ".tools" / "VISE")
PSK_PATH = str(_UMODEL_OUT / "BioD_Cat002_080Reapers" / "SkeletalMesh3" / "SovereignA_MDL.psk")
HARBINGER_PSK_PATH = str(_UMODEL_OUT / "BioD_End001_900Facility" / "SkeletalMesh3" / "HarbingerA_MDL.psk")
PSA_PATH = str(_UMODEL_OUT / "BioD_Cat002_080Reapers" / "AnimSet" / "BioAnimSetData_0.psa")
TAKEOFF_PSA_PATH = str(_UMODEL_OUT / "BioD_ProEar_140Invasion" / "AnimSet" / "Sov_anims.psa")
TEX_DIR = str(_UMODEL_OUT / "BioD_Cat002_080Reapers" / "Texture2D")
DONOR_DR = str(_DONORS / "Prop_Am_Camera_Action_01a.#dr")
DONOR_TYP = str(_DONORS / "am_electronics.#typ")
EMISSIVE_DONOR_DR = str(_DONORS / "le_led_diode_02_red.#dr")
# 3904 B system + 4784 B graphics. (0xF3B/0x12C1, 3888 + 4800, was wrong: a system pointer leads to
# 0xF38, and the last index buffer ends at graphics 4784. That split crashed REQUEST_MODEL twice.)
EMISSIVE_DR_FLAGS = (0x00000F4B, 0x000012B1)  # shader 0xb755d549 (emissive, EmissiveMultiplier 628)
EMISSIVE_TEX_PARAM = 0x8E0D63EE
EMISSIVE_MULT_PARAM = 0x5EEBED48  # joaat("EmissiveMultiplier"); the donor's value is 628
# Self-lit beam: 220 m rods (the drawable writer keeps geometry within +-128 m of the origin)
BEAM_SEG_LEN_M = 220.0
# Its radius: ME3's beam (Reaper_Beam_Attack, the same for every Reaper, whose bright body is 160 units, 1.6 m,
# across). `BEAM_R_M` in src/model.rs is the same number.
BEAM_R_M = 0.8
STOCK_POOL_1_3 = ""  # in the GTA VI folder: --stock-pool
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
TPL_NORM_2K = 0x2593A82C9DABC1F9  # BC1_UNORM      2048x2048 mips=10 mode=0 (64 KiB tiles)
# First word of a texture record: 4096x4096 with 11 mips (of which 3 are counted in the second word).
# This pool has none that big; the game's own (36 in octa_imposters.ttpf) differ from the 2048x2048 ones
# above in this word only.
RECORD_SIZE_4K = 0x83FFCFFF

TARGET_HEIGHT_M = 640.0
CREST_SPLIT_Z_M = 65.0          # local Z above Root where upper spire splits to reaper_sov_crest (at 320 m; scaled with --height)
CREST_ORIGIN_Z_ON_ROOT = 120.0  # local +Z origin offset of reaper_sov_crest relative to Root (at 320 m; scaled with --height)
# VISE drawable_write stores cluster centres on a 1/16 m grid in 12 bits: +-128 m from the model origin.
# Any part reaching further than this from its origin is split into sub-parts with their own origins.
CLUSTER_SAFE_M = 118.0
# Archetype draw and HD-texture distances. They grow with the Reaper (set in main from --height): at
# 2 km it starts its descent 4-5.6 km from the player, past the old fixed 4,500 m HD distance, and
# drew untextured (white) until it was low (2026-12-22). 640 m, 960 m and 160 m builds keep 8,000 / 4,500.
# (More than 10 km does nothing: the game draws no object further off than that. 2026-12-25)
LOD_DIST_M = 8000.0
HD_TEX_DIST_M = 4500.0
_SRC_DIR = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "src")

# Per-class build settings. Part names below are Sovereign's; other classes swap in their prefix.
CLASS_PROFILES = {
    "sovereign": {"prefix": "reaper_sov", "height": TARGET_HEIGHT_M, "gen_rs": "parts_gen.rs", "meta": "reaper_rig_meta.json",
                  "shape": "reaper_sov_shape.bin"},
    "harbinger": {"prefix": "reaper_har", "height": 960.0, "gen_rs": "parts_har.rs", "meta": "reaper_har_meta.json",
                  "shape": "reaper_har_shape.bin"},
    # ME3 codex size; its own skeleton, animations and textures (tools/build_destroyer.py)
    "destroyer": {"prefix": "reaper_des", "height": 160.0, "gen_rs": "parts_des.rs", "meta": "reaper_des_meta.json",
                  "anims": "reaper_des_anims.bin", "shape": "reaper_des_shape.bin"},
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
# ME3's take-off (`SOV_TakeOff`, 35 s, from the opening invasion of Earth), appended to the bank. It
# starts on idle frame 0; the first 1.5 s are left out, in which a front foot steps to a new spot (in a
# city there is no telling what it would land on), and so is what comes once it is out of sight.
TAKEOFF_CLIP = "SOV_TakeOff"
TAKEOFF_FROM_S, TAKEOFF_TO_S = 1.5, 19.5
CREASE_ANGLE_DEG = 32.0

# The animated BioWare bones baked into reaper_anims.bin, one pose slot each: (part, bone that drives
# it, bones whose mesh rides it). The first 14 are the hull and legs. The other 12 are the upper body
# (ME3's "tail", which sways), shoulders, hips and the outer two joints of the six upper claws, which
# used to be frozen into the hull at SOV_Idle frame 0 (until 2026-12-23).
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
    ("reaper_sov_tail1",   "Tail01",     {"Tail01"}),
    ("reaper_sov_tail2",   "Tail02",     {"Tail02"}),
    ("reaper_sov_sho_l",   "LeftClav",   {"LeftClav"}),
    ("reaper_sov_sho_r",   "RigthClav",  {"RigthClav"}),  # BioWare's spelling
    ("reaper_sov_hip_l",   "LeftHip",    {"LeftHip"}),
    ("reaper_sov_hip_r",   "RightHip",   {"RightHip"}),
    ("reaper_sov_claw_l1", "LeftClaw02", {"LeftClaw02", "LeftClaw03"}),
    ("reaper_sov_claw_l2", "LeftClaw05", {"LeftClaw05", "LeftClaw06"}),
    ("reaper_sov_claw_l3", "LeftClaw08", {"LeftClaw08", "LeftClaw09"}),
    ("reaper_sov_claw_r1", "RightClaw02", {"RightClaw02", "RightClaw03"}),
    ("reaper_sov_claw_r2", "RightClaw05", {"RightClaw05", "RightClaw06"}),
    ("reaper_sov_claw_r3", "RightClaw08", {"RightClaw08", "RightClaw09"}),
]
N_LEG_SLOTS = 14  # the slots before the upper body's
# Parts whose faces use both textures; the Legs-material ones become a second part on the same bone
TWO_TEX_PARTS = {"reaper_sov_sho_l", "reaper_sov_sho_r", "reaper_sov_hip_l", "reaper_sov_hip_r"}
# Body joints whose edges drift up to 21 m apart at 2 km. Each side also carries a copy of the other
# side's faces along the joint: a strip that starts on its own edge and slopes down under the other side,
# JOINT_SINK_320 deep at its far end JOINT_REACH_320 away. So nothing shows through the gap.
BODY_JOINTS = (("Root", "Tail01"), ("Tail01", "Tail02"))
JOINT_SINK_320 = 2.0
JOINT_REACH_320 = 6.0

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
        # The rod is the body's width. In ME3 the body fades out there into a red glow; a solid rod can't, so its
        # rim keeps the glow's own red. (At a quarter of the middle it looked like the edge of a dark pipe up close.)
        p_body = 0.6 + 0.4 * prof(x, 1.0, 1.4)
        p_core = prof(x, 0.625, 2.2)
        p_dark = prof(x, 0.75, 1.2)
        for j in range(size):
            n = max(nd[i, j] / 255.0, 0.35 * x)   # nor does the rim go black where the noise is dark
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
    """Prepares the Reapers' pictures and encodes them (`encode_dgtex`)."""
    work_png_dir.mkdir(parents=True, exist_ok=True)

    print("\nPreparing & encoding genuine Mass Effect 3 + Molten Beam .dgtex textures:")
    body_diff_png = prepare_me3_diffuse_png("SovereignA_Body", 4096, work_png_dir / "reaper_body_diff.png")
    body_norm_png = prepare_me3_normal_png("SovereignA_Body", 4096, work_png_dir / "reaper_body_norm.png")
    legs_diff_png = prepare_me3_diffuse_png("SovereignA_Legs", 4096, work_png_dir / "reaper_legs_diff.png")
    legs_norm_png = prepare_me3_normal_png("SovereignA_Legs", 4096, work_png_dir / "reaper_legs_norm.png")
    molten_png = generate_molten_metal_png(1024, work_png_dir / "reaper_molten_diff.png")
    beam_png = generate_beam_red_png(1024, work_png_dir / "reaper_beam_red.png")
    beam_me3_png = generate_beam_me3_png(1024, work_png_dir / "reaper_beam_me3.png")

    # Sovereign's (and Harbinger's) at ME3's full 4096x4096: about 4 texels a metre on 2 km of Reaper
    har_eye_png = generate_harbinger_eye_png(1024, work_png_dir / "reaper_har_eye.png")

    specs = [
        ("body_diff",   "reaper_sov_body_diff",   body_diff_png, TPL_DIFF_2K, False, RECORD_SIZE_4K),
        ("body_norm",   "reaper_sov_body_norm",   body_norm_png, TPL_NORM_2K, True, RECORD_SIZE_4K),
        ("legs_diff",   "reaper_sov_legs_diff",   legs_diff_png, TPL_DIFF_2K, False, RECORD_SIZE_4K),
        ("legs_norm",   "reaper_sov_legs_norm",   legs_norm_png, TPL_NORM_2K, True, RECORD_SIZE_4K),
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
    return encode_dgtex(specs, out_dgtex_dir)


def encode_dgtex(specs, out_dgtex_dir: pathlib.Path) -> dict:
    """Encodes pictures into VISE 0.9.0 DGTX v2 (.dgtex) files for ttdb_props_1_3.ttpf. Each of `specs`: what it is
    called here, its texture's name, the picture, the stock texture it takes after, and whether it is a normal map.
    Returns dict mapping logical slot name -> (final_tex_name, key64, name_hash32).
    """
    pool = ttpf.read_pool_directory(pathlib.Path(STOCK_POOL_1_3))
    out_dgtex_dir.mkdir(parents=True, exist_ok=True)
    result = {}
    used_keys = set()
    for logical, base_name, png_path, tpl_key, is_norm, *size_word in specs:
        rec = pool["records"][pool["index_of"][tpl_key]]
        if size_word:
            rec = struct.pack("<I", size_word[0]) + rec[4:]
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
    and spatial cluster sorting. The triangles keep the winding they come with (outward, as ME3's). Until
    2026-12-23 each piece was turned round if it seemed to face its own centre, which turned hollow
    pieces inside out: the game then draws nothing there and the sky shows through the hull.
    """
    if not tris:
        return vmesh.Mesh()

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
    """Replaces the donor's collision shapes with boxes fitted to the mesh."""
    _, _, sf, gf = struct.unpack_from("<4I", zdr_bytes, 0)
    r = vzdr.Resource(zdr_bytes[rsc8.HEADER_SIZE:], sf & rsc8.SYSTEM_SIZE_MASK)
    ph = r.sp(0xC8)
    assert ph is not None, f"{name}: the donor has no collision composite"
    boxes = collision_boxes.fit_boxes([tuple(p) for p in mesh_obj.pos], [tuple(t) for t in mesh_obj.tris])
    collision_boxes.write_boxes(r.sys, ph, r.sp, boxes, vzdr.SYS)
    return rsc8.resource(r.sys, r.gfx, sf, gf)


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


_EXPORTED = {}  # name -> mesh, for write_shape


def write_shape(path: str, parts: list):
    """The body parts' bare meshes in their bones' frames, in the order of the Rust part table. The
    plugin tests sight lines against them (src/shape.rs, which has the format). From the player's own
    ME3 LE files like the models, so never committed."""
    buf = bytearray(b"RVS1" + struct.pack("<I", len(parts)))
    n_tris = 0
    for name, _, pose_idx, origin in parts:
        mesh = _EXPORTED.get(name)  # self-lit parts (eyes, the projector's glow) hide nothing
        index, verts, tris = {}, [], []
        for t in mesh.tris if mesh else ():
            tri = []
            for i in t:
                v = struct.pack("<3f", *(mesh.pos[i][k] + origin[k] for k in range(3)))
                if v not in index:
                    index[v] = len(verts)
                    verts.append(v)
                tri.append(index[v])
            if len(set(tri)) == 3:
                tris.append(struct.pack("<3H", *tri))
        buf += struct.pack("<3I", pose_idx, len(verts), len(tris)) + b"".join(verts) + b"".join(tris)
        n_tris += len(tris)
    with open(path, "wb") as f:
        f.write(buf)
    print(f"Wrote the parts' shapes -> {path} ({len(parts)} parts, {n_tris} triangles, {len(buf):,} B)")


def export_mesh_to_rage(mesh_obj, name: str, out_stream_dir: str, donor_dr: bytes, donor_typ: bytes,
                        diff_tex: dict, norm_tex: dict | None = None, lod_dist: float | None = None):
    _EXPORTED[name] = mesh_obj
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
    typ_sys = patch_archetype_bounds(typ_sys, name, sym_extent, lod_dist=lod_dist or LOD_DIST_M, hd_dist=HD_TEX_DIST_M)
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
                                 emissive_tex: dict, lod_dist: float | None = None,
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
    typ_sys = patch_archetype_bounds(typ_sys, name, sym_extent, lod_dist=lod_dist or LOD_DIST_M, hd_dist=HD_TEX_DIST_M)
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

def build_landing_descend_pose(bones, rwp, rwr, bone_idx, scale: float, idle_wp, idle_wr):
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

    # The upper body, shoulders, hips and claws hold their standing shape (idle frame 0) on the Root
    root = bone_idx["Root"]
    turn = qnorm(qmul(lwr[root], qconj(idle_wr[root])))
    for _, drive_bone, _ in ANIM_BONE_SPECS[N_LEG_SLOTS:]:
        bi = bone_idx[drive_bone]
        v = qrot(turn, tuple(idle_wp[bi][k] - idle_wp[root][k] for k in range(3)))
        lwp[bi] = tuple(lwp[root][k] + v[k] for k in range(3))
        lwr[bi] = qnorm(qmul(turn, idle_wr[bi]))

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


# The back legs' thighs end in two prongs that reach 12 m (at 320 m) past the knee, inside the shin's
# shell. Bent past about 80 degrees, as BioWare's walk does and a foot on a roof does more, they came
# out through the back of the shin (seen in game 2026-12-23; ME3's own mesh does it too). So what lies
# more than this far past the knee, along the shin, rides the shin instead, held where it is when the
# Reaper stands (idle frame 0), so it looks the same at rest and stays in the shell as the knee bends.
PRONG_CUT_320 = 2.9


def move_knee_prongs(pts, wedges, faces, best_w, bone_idx, rwp, rwr, idle_wp, idle_wr, scale_320, cut_320=PRONG_CUT_320):
    """Cuts each back thigh's faces across the shin's axis, `cut_320` m past the knee, and gives the far
    side to the shin. Appends to `pts`, `wedges` and `best_w`; returns the new face list."""
    out = list(faces)
    for thigh, shin, ankle in (("LeftLeg01", "LeftLeg02", "LeftLeg03"), ("RightLeg01", "RightLeg02", "RightLeg03")):
        if any(b not in bone_idx for b in (thigh, shin, ankle)):
            continue
        t_i, s_i, knee = bone_idx[thigh], bone_idx[shin], rwp[bone_idx[shin]]
        axis = [rwp[bone_idx[ankle]][k] - knee[k] for k in range(3)]
        length = math.sqrt(sum(a * a for a in axis))
        axis = [a / length for a in axis]
        limit = cut_320 / scale_320
        moved = {}
        turn_t = qnorm(qmul(idle_wr[t_i], qconj(rwr[t_i])))
        turn_s = qnorm(qmul(idle_wr[s_i], qconj(rwr[s_i])))

        def held(p):
            """Where on the (bind pose) shin a thigh point lies when it stands."""
            v = qrot(turn_t, tuple(p[k] - rwp[t_i][k] for k in range(3)))
            v = qrot(qconj(turn_s), tuple(idle_wp[t_i][k] + v[k] - idle_wp[s_i][k] for k in range(3)))
            return tuple(knee[k] + v[k] for k in range(3))

        def side(w):
            return sum((pts[wedges[w][0]][k] - knee[k]) * axis[k] for k in range(3)) - limit

        def on_bone(w, bone):
            """A copy of wedge `w` that rides `bone`."""
            pi = wedges[w][0]
            if bone == t_i and best_w.get(pi, (0.0, 0))[1] == t_i:
                return w
            if (w, bone) not in moved:
                if (pi, bone, "p") not in moved:
                    moved[(pi, bone, "p")] = len(pts)
                    best_w[len(pts)] = (1.0, bone)
                    pts.append(held(pts[pi]) if bone == s_i else pts[pi])
                moved[(w, bone)] = len(wedges)
                wedges.append((moved[(pi, bone, "p")],) + tuple(wedges[w][1:]))
            return moved[(w, bone)]

        def crossing(a, b):
            """A new wedge where edge a-b meets the cut."""
            a, b = min(a, b), max(a, b)
            if (a, b, "x") not in moved:
                da, db = side(a), side(b)
                t = da / (da - db)
                pa, pb = pts[wedges[a][0]], pts[wedges[b][0]]
                best_w[len(pts)] = (1.0, t_i)
                pts.append(tuple(pa[k] + (pb[k] - pa[k]) * t for k in range(3)))
                wa, wb = wedges[a], wedges[b]
                moved[(a, b, "x")] = len(wedges)
                wedges.append((len(pts) - 1, wa[1] + (wb[1] - wa[1]) * t, wa[2] + (wb[2] - wa[2]) * t) + tuple(wa[3:]))
            return moved[(a, b, "x")]

        kept, n_cut, n_moved = [], 0, 0
        for f in out:
            bones = [best_w.get(wedges[w][0], (0.0, 0))[1] for w in f[:3]]
            if max(set(bones), key=bones.count) != t_i or all(side(w) <= 0.0 for w in f[:3]):
                kept.append(f)
                continue
            near, far = [], []
            for i in range(3):
                a, b = f[i], f[(i + 1) % 3]
                (near if side(a) <= 0.0 else far).append(a)
                if (side(a) <= 0.0) != (side(b) <= 0.0):
                    x = crossing(a, b)
                    near.append(x)
                    far.append(x)
            n_cut += bool(near)
            n_moved += 1
            for poly, bone in ((near, t_i), (far, s_i)):
                poly = [on_bone(w, bone) for w in poly]
                kept += [(poly[0], poly[i], poly[i + 1]) + tuple(f[3:]) for i in range(1, len(poly) - 1)]
        out = kept
        print(f"  {thigh}: {n_moved} faces past the knee now ride {shin} ({n_cut} of them cut)")
    return out


def bake_bioware_animations(bones, rwp, rwr, bone_idx, scale: float, height_m: float, out_bin_path: str):
    psa_data, ko, bn_cnt, abone_map, seqs = parse_psa(PSA_PATH)
    idle_info = seqs["SOV_Idle"]
    walk_info = seqs["SOV_Walk"]
    h_mult = height_m / 160.0

    def extract_pose(frame_idx, ref_x_cm: float, clips=(psa_data, ko, bn_cnt, abone_map)):
        wp, wr = eval_psa_fk(*clips, bones, frame_idx)
        poses = []
        for _, drive_bone, _ in ANIM_BONE_SPECS:
            bi = bone_idx[drive_bone]
            p = ((wp[bi][0] - ref_x_cm) * scale, wp[bi][1] * scale, wp[bi][2] * scale)
            q_delta_ue3 = qnorm(qmul(wr[bi], qconj(rwr[bi])))
            poses.append((ue3_to_rage_vec(p), ue3_to_rage_quat(q_delta_ue3)))
        return poses, wp

    wp_idle0, wr_idle0 = eval_psa_fk(psa_data, ko, bn_cnt, abone_map, bones, idle_info["first"])
    ref_x_cm = wp_idle0[bone_idx["Root"]][0]

    landing_poses = build_landing_descend_pose(bones, rwp, rwr, bone_idx, scale, wp_idle0, wr_idle0)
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

    # "TOFF", frames, frames/s, then the poses with the way it flies still in them
    t_data, t_ko, t_cnt, t_map, t_seqs = parse_psa(TAKEOFF_PSA_PATH)
    off = t_seqs[TAKEOFF_CLIP]
    off_step = max(1, int(round(off["rate"] / ANIM_BAKE_FPS)))
    ks = range(int(TAKEOFF_FROM_S * off["rate"]), min(off["frames"], int(TAKEOFF_TO_S * off["rate"]) + 1), off_step)
    off_frames = [extract_pose(off["first"] + k, ref_x_cm, (t_data, t_ko, t_cnt, t_map))[0] for k in ks]
    buf += struct.pack("<4sIf", b"TOFF", len(off_frames), ANIM_BAKE_FPS)
    for frame_poses in off_frames:
        for p, q in frame_poses:
            buf += struct.pack("<7f", p[0], p[1], p[2], q[0], q[1], q[2], q[3])

    os.makedirs(os.path.dirname(out_bin_path), exist_ok=True)
    open(out_bin_path, "wb").write(buf)
    print(f"Baked BioWare animations -> {out_bin_path} ({len(buf):,} B): idle={len(idle_frames)}f, walk={len(walk_frames)}f, take-off={len(off_frames)}f, avg_vel={avg_vel:.2f} m/s, stomps={len(stomp_events)}")
    return wp_idle0, wr_idle0, ref_x_cm, avg_vel


# Sovereign's beams start at the round ports on its two underside projector arms: on each arm's
# outboard side, beside the barrel with the lit holes, a 4.2 m-wide tube points forward and down along
# the barrel's line. The user picked them out in game (2026-12-22). They are flat 16-sided faces in the
# FrontClav mesh: centre (10.58, -3.50, -11.14), radius 2.12, normal (0.138, 0.616, -0.776),
# FrontClav-local RAGE metres at 320 m (x mirrored per side, L = -x; scratch `sovsock\disc.py`).
# Each muzzle sits 0.1 m out along the normal. Before: ME3's eye sockets (the same day), and before
# that the barrel tips.
SOVEREIGN_PORT_320 = (10.594, -3.438, -11.218)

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
                       guns: list, eyes: list, beam_seg_len_m: float = BEAM_SEG_LEN_M, charged: tuple = None):
    """Writes src/parts_gen.rs (Sovereign) or src/parts_har.rs (Harbinger): the parts this build
    produced, in spawn order, its guns and its leg capsules, for the Rust rig (types: src/model.rs).
    `charged`: the thicker rods of a charged shot (name, hash, rod length, times as thick), if it has one."""
    def vec(v, d):
        return "[" + ", ".join(f"{c:.{d}f}" for c in v) + "]"

    lines = [
        f"//! Generated by `tools/build_reaper_props.py --class {cls} --height {height_m:g}`. Do not edit by hand:",
        "//! rebuild the assets instead. Body parts in spawn order, each driven by one pose bone",
        "//! (`pose_idx`, 0 = Root) with its model origin at `origin` in that bone's frame (RAGE m).",
        "",
        "use crate::model::{BodyPart, " + ("ChargedBeam, " if charged else "") + "GunMount, LegCapsule, ReaperModel};",
        "",
        "pub static MODEL: ReaperModel = ReaperModel {",
        f"    height_m: {height_m:.1f},",
        f'    core_name: "{core[0]}",',
        f"    core_hash: 0x{core[1]:016X},",
        f'    beam_name: "{beam[0]}",',
        f"    beam_hash: 0x{beam[1]:016X},",
        f"    beam_seg_len_m: {beam_seg_len_m:.1f},",
        "    charged_beam: " + (f'Some(ChargedBeam {{ name: "{charged[0]}", hash: 0x{charged[1]:016X}, '
                                f'seg_len_m: {charged[2]:.1f}, width: {charged[3]:.1f} }})' if charged else "None") + ",",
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
    global PSK_PATH, PSA_PATH, TAKEOFF_PSA_PATH, TEX_DIR, DONOR_DR, DONOR_TYP, STOCK_POOL_1_3, EMISSIVE_DONOR_DR, LOD_DIST_M, HD_TEX_DIST_M

    repo_root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    ap = argparse.ArgumentParser(description="Build one Reaper class's RAGE9 props, the .dgtex textures, and its Rust part table (Sovereign also writes the shared animations)")
    ap.add_argument("--class", dest="cls", choices=sorted([*CLASS_PROFILES, "military"]), default="sovereign",
                    help="\"military\" builds the missiles, rocket pods and searchlights (tools/build_military.py), which need nothing from ME3")
    ap.add_argument("--vise-dir", default=DEFAULT_VISE_DIR, help="Path to local VISE repo clone")
    ap.add_argument("--psk", default=None, help="Path to extracted SovereignA_MDL.psk or HarbingerA_MDL.psk")
    ap.add_argument("--psa", default=PSA_PATH, help="Path to extracted BioAnimSetData_0.psa")
    ap.add_argument("--takeoff-psa", default=TAKEOFF_PSA_PATH, help="Path to Sov_anims.psa extracted from BioD_ProEar_140Invasion.pcc")
    ap.add_argument("--tex-dir", default=TEX_DIR, help="Directory with extracted SovereignA_*_{Diff,Norm,Spec}.png")
    ap.add_argument("--donor-dr", default=DONOR_DR, help="Path to extracted Prop_Am_Camera_Action_01a.#dr")
    ap.add_argument("--donor-typ", default=DONOR_TYP, help="Path to extracted am_electronics.#typ")
    ap.add_argument("--lamp-typ", default=str(_REPO / ".work" / "donor" / "am_lights_misc.#typ"),
                    help="Military only: path to extracted am_lights_misc.#typ (the light of the helicopters' searchlights)")
    ap.add_argument("--emissive-donor", default=EMISSIVE_DONOR_DR,
                    help="Path to extracted le_led_diode_02_red.#dr (self-lit shader for the beams and projector cores)")
    ap.add_argument("--stock-pool", required=True, help="Path to GTA VI data/ttdb/props/ttdb_props_1_3.ttpf")
    ap.add_argument("--height", type=float, default=None, help="Height in metres (default: Sovereign 640, Harbinger 960, Destroyer 160)")
    ap.add_argument("--out", default=str(_REPO / ".work" / "rage9_stream"))
    ap.add_argument("--dgtex-out", default=str(_REPO / ".work" / "dgtex_out"))
    ap.add_argument("--meta", default=None)
    ap.add_argument("--anims", default=os.path.join(repo_root, "src", "reaper_anims.bin"))
    ap.add_argument("--destroyer-dir", default=str(_UMODEL_OUT),
                    help="Destroyer only: umodel output folder holding BioD_Gth002_999Reaper and BioD_Kro002_875Reaper")
    args = ap.parse_args()

    if args.cls == "military":
        import build_military
        LOD_DIST_M, HD_TEX_DIST_M = 8000.0, 4500.0
        STOCK_POOL_1_3 = args.stock_pool
        load_vise_modules(args.vise_dir)
        build_military.build(args, sys.modules[__name__])
        return
    profile = CLASS_PROFILES[args.cls]
    harbinger = args.cls == "harbinger"
    args.height = args.height or profile["height"]
    LOD_DIST_M = max(8000.0, 5.0 * args.height)
    HD_TEX_DIST_M = max(4500.0, 4.5 * args.height)
    args.meta = args.meta or os.path.join(repo_root, profile["meta"])
    # For every class: the Destroyer's build makes the shared textures as well
    PSK_PATH = args.psk or (HARBINGER_PSK_PATH if harbinger else PSK_PATH)
    PSA_PATH = args.psa
    TAKEOFF_PSA_PATH = args.takeoff_psa
    TEX_DIR = args.tex_dir
    DONOR_DR = args.donor_dr
    DONOR_TYP = args.donor_typ
    EMISSIVE_DONOR_DR = args.emissive_donor
    STOCK_POOL_1_3 = args.stock_pool
    load_vise_modules(args.vise_dir)
    if args.cls == "destroyer":
        import build_destroyer
        build_destroyer.build(args, sys.modules[__name__], profile)
        return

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
        assigned = "reaper_sov_claws" if "Claw" in bn else "reaper_sov_hull"
        for part_name, _, bset in ANIM_BONE_SPECS[1:]:
            if bn in bset:
                assigned = part_name
                break
        bone_to_part[bi] = assigned

    print("Back thighs' prongs:")
    faces = move_knee_prongs(pts, wedges, faces, best_w, bone_idx, rwp, rwr, idle0_wp, idle0_wr, scale * 320.0 / args.height)

    root_bi = bone_idx["Root"]
    inv_idle0_root_q = qconj(idle0_wr[root_bi])
    hull_static_pts = list(pts)
    upper_parts = {name for name, _, _ in ANIM_BONE_SPECS[N_LEG_SLOTS:]}
    on_hull = {"reaper_sov_hull", "reaper_sov_claws"} | upper_parts  # faces may span two of these
    for pidx, (_, bi) in best_w.items():
        if bone_to_part.get(bi) in on_hull and bi != root_bi:
            v_rel = (pts[pidx][0] - rwp[bi][0], pts[pidx][1] - rwp[bi][1], pts[pidx][2] - rwp[bi][2])
            q_d = qnorm(qmul(idle0_wr[bi], qconj(rwr[bi])))
            v_idle_w = qrot(q_d, v_rel)
            v_idle_w = (idle0_wp[bi][0] + v_idle_w[0], idle0_wp[bi][1] + v_idle_w[1], idle0_wp[bi][2] + v_idle_w[2])
            v_from_iroot = (v_idle_w[0] - idle0_wp[root_bi][0], v_idle_w[1] - idle0_wp[root_bi][1], v_idle_w[2] - idle0_wp[root_bi][2])
            v_in_rroot = qrot(qnorm(qmul(rwr[root_bi], inv_idle0_root_q)), v_from_iroot)
            hull_static_pts[pidx] = (rwp[root_bi][0] + v_in_rroot[0], rwp[root_bi][1] + v_in_rroot[1], rwp[root_bi][2] + v_in_rroot[2])

    def ride(p, bi, drive_bi):
        """Where a point of bone `bi` lies on `drive_bi` (both in the bind pose) so that it is in its
        place in idle frame 0."""
        t = qnorm(qmul(idle0_wr[bi], qconj(rwr[bi])))
        d = qnorm(qmul(idle0_wr[drive_bi], qconj(rwr[drive_bi])))
        v = qrot(t, tuple(p[k] - rwp[bi][k] for k in range(3)))
        v = qrot(qconj(d), tuple(idle0_wp[bi][k] + v[k] - idle0_wp[drive_bi][k] for k in range(3)))
        return tuple(rwp[drive_bi][k] + v[k] for k in range(3))

    def upper_point(pidx, drive_bi):
        """A point of a part of the upper body: whichever bone it belongs to (the claws' tips, or the far
        side of a joint), it is in its place in idle frame 0."""
        bi = best_w.get(pidx, (0.0, drive_bi))[1]
        return pts[pidx] if bi == drive_bi else ride(pts[pidx], bi, drive_bi)

    # Partition faces into rigid body parts, one or more per bone (hull above CREST_SPLIT_Z_M is reaper_sov_crest)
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
    for name, bone, _ in ANIM_BONE_SPECS[N_LEG_SLOTS:]:
        all_body_names.append((name, bone, (0.0, 0.0, 0.0), "legs" if "claw" in name else "body"))
        if name in TWO_TEX_PARTS:
            all_body_names.append((name + "_m", bone, (0.0, 0.0, 0.0), "legs"))
    pose_of_bone = {bone: i for i, (_, bone, _) in enumerate(ANIM_BONE_SPECS)}  # every class shares them
    pose_of_part = {name: pose_of_bone[bone] for name, bone, _, _ in all_body_names}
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
        elif part in TWO_TEX_PARTS and mat == 1:
            part += "_m"
        part_faces[part].append((w0, w1, w2, mat))

    # Joint covers: part -> triangles of the other side of its joint, as they lie on its own bone
    covers = {}

    def where(w):
        return tuple(round(c, 0) for c in pts[wedges[w][0]])

    def bone_of(f):
        b = [best_w.get(wedges[w][0], (0.0, 0))[1] for w in f[:3]]
        return b[0] if b[0] in (b[1], b[2]) else b[1]

    def normal(f):
        a, b, c = (pts[wedges[w][0]] for w in f[:3])
        u, v = [b[k] - a[k] for k in range(3)], [c[k] - a[k] for k in range(3)]
        return (u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0])

    # Which way the mesh is wound: its signed volume is positive when these normals point out
    volume = sum(sum(n * p for n, p in zip(normal(f), pts[wedges[f[0]][0]])) for f in faces)
    unit = 320.0 / args.height * scale  # m at 320 m per mesh unit
    inward = -math.copysign(JOINT_SINK_320 / unit, volume)
    reach = JOINT_REACH_320 / unit
    for joint in BODY_JOINTS:
        sides = [[f for f in faces if bone_of(f) == bone_idx[b]] for b in joint]
        edge = {where(w) for f in sides[0] for w in f[:3]} & {where(w) for f in sides[1] for w in f[:3]}
        sunk = {}  # position -> summed normals of the faces round it
        for f in sides[0] + sides[1]:
            n = normal(f)
            for w in f[:3]:
                acc = sunk.setdefault(where(w), [0.0, 0.0, 0.0])
                for k in range(3):
                    acc[k] += n[k]

        def cover_point(w, drive_bi, depth):
            pidx, n = wedges[w][0], sunk[where(w)]
            length = math.sqrt(sum(c * c for c in n)) or 1.0
            p = tuple(pts[pidx][k] + n[k] / length * inward * depth for k in range(3))
            bi = best_w.get(pidx, (0.0, drive_bi))[1]
            return p if bi == drive_bi else ride(p, bi, drive_bi)

        for bone, other_faces in ((joint[1], sides[0]), (joint[0], sides[1])):
            ring = [f for f in other_faces if any(where(w) in edge for w in f[:3])]
            on_edge = {where(w): w for f in ring for w in f[:3] if where(w) in edge}
            # Each far corner is drawn in towards the nearest edge point, the same for every triangle that
            # shares it, so the cover is one unbroken strip
            drawn_in = {}
            for f in ring:
                for w in f[:3]:
                    at = where(w)
                    if at in edge or at in drawn_in:
                        continue
                    e = min(on_edge.values(), key=lambda e: math.dist(pts[wedges[e][0]], pts[wedges[w][0]]))
                    a, p = cover_point(e, bone_idx[bone], 0.0), cover_point(w, bone_idx[bone], 0.0)
                    t = min(1.0, reach / max(math.dist(a, p), 1e-3))
                    down = tuple(c - q for c, q in zip(cover_point(w, bone_idx[bone], 1.0), p))
                    drawn_in[at] = (tuple(a[k] + (p[k] - a[k]) * t + down[k] for k in range(3)), t)
            tris = []
            for f in ring:
                near = [w for w in f[:3] if where(w) in edge]
                tri = []
                for w in f[:3]:
                    u, v = wedges[w][1], wedges[w][2]
                    if where(w) in edge:
                        p = cover_point(w, bone_idx[bone], 0.0)
                    else:
                        p, t = drawn_in[where(w)]
                        u = sum(wedges[e][1] for e in near) / len(near) * (1.0 - t) + u * t
                        v = sum(wedges[e][2] for e in near) / len(near) * (1.0 - t) + v * t
                    tri.append((p, u, v, (bone, w)))
                tris.append(tri)
            name = next(n for n, b, _ in ANIM_BONE_SPECS if b == bone)
            covers.setdefault(name, []).extend(tris)
            print(f"  joint {joint[0]}-{joint[1]}: {len(edge)} edge points, {len(tris)} covering triangles on {name}")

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

    def split_for_clusters(tris_rec, origin, depth=0):
        """Splits a part whose vertices reach beyond CLUSTER_SAFE_M from `origin` along its longest
        axis (by triangle centroid), giving each half its own origin at its bounding-box centre."""
        pts_ = [v[0] for t in tris_rec for v in t]
        lo = [min(q[k] for q in pts_) for k in range(3)]
        hi = [max(q[k] for q in pts_) for k in range(3)]
        reach = max(max(abs(lo[k] - origin[k]), abs(hi[k] - origin[k])) for k in range(3))
        if reach <= CLUSTER_SAFE_M or depth >= 8 or len(tris_rec) < 2:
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

    def tris_reach(tris_rec, origin):
        pts_ = [v[0] for t in tris_rec for v in t]
        return max(abs(q[k] - origin[k]) for q in pts_ for k in range(3))

    def subdivide_long(tris_rec, max_edge):
        """Splits every triangle with an edge longer than `max_edge` into four at its edge midpoints
        (repeatedly), so a part made of a few huge triangles (Sovereign's crest at 2 km) can still be
        split for the cluster limit. Midpoints are keyed by their edge, so neighbours stay welded."""
        def mid(a, b):
            ka, kb = sorted((a[2], b[2]), key=repr)
            pos = tuple((a[0][k] + b[0][k]) * 0.5 for k in range(3))
            uv = ((a[1][0] + b[1][0]) * 0.5, (a[1][1] + b[1][1]) * 0.5)
            return (pos, uv, ("mid", ka, kb))
        def edge(a, b):
            return math.dist(a[0], b[0])
        out, todo = [], list(tris_rec)
        while todo:
            t = todo.pop()
            if max(edge(t[0], t[1]), edge(t[1], t[2]), edge(t[2], t[0])) <= max_edge:
                out.append(t)
                continue
            m01, m12, m20 = mid(t[0], t[1]), mid(t[1], t[2]), mid(t[2], t[0])
            todo += [[t[0], m01, m20], [m01, t[1], m12], [m20, m12, t[2]], [m01, m12, m20]]
        return out

    def export_body_part(part_name, drive_bone, tris_rec, part_origin, tex_group):
        """Exports one rigid body part (split for the cluster limit if needed) and records it
        for parts_gen.rs; leg parts also get their fitted capsules."""
        subs = split_for_clusters(tris_rec, tuple(part_origin))
        if any(tris_reach(st, so) > CLUSTER_SAFE_M + 6.0 for st, so in subs):
            # Triangles too big to split between sub-parts: subdivide them, then split again
            n0 = len(tris_rec)
            tris_rec = subdivide_long(tris_rec, CLUSTER_SAFE_M * 0.5)
            print(f"  [{part_name}] has triangles too big to split: {n0} -> {len(tris_rec)} triangles")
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
        drive_bi = bone_idx[drive_bone]
        src_pts = hull_static_pts if drive_bone == "Root" else pts
        # Triangles with bone-relative RAGE positions (before any origin offset)
        tris_rec = []
        for w0, w1, w2, mat in part_faces[part_name]:
            rec = []
            for wi in (w0, w2, w1):  # RAGE winding
                pidx, u, v, _ = wedges[wi]
                p = upper_point(pidx, drive_bi) if part_name.removesuffix("_m") in upper_parts else src_pts[pidx]
                d_ue3 = ((p[0] - orig_cm[0]) * scale, (p[1] - orig_cm[1]) * scale, (p[2] - orig_cm[2]) * scale)
                rec.append((ue3_to_rage_vec(d_ue3), (u, v), (pidx, round(u, 4), round(v, 4))))
            tris_rec.append(rec)
        for tri in covers.get(part_name, []):
            rec = []
            for p, u, v, pidx in (tri[0], tri[2], tri[1]):  # RAGE winding
                d_ue3 = tuple((p[k] - orig_cm[k]) * scale for k in range(3))
                rec.append((ue3_to_rage_vec(d_ue3), (u, v), ("cover", pidx, round(u, 4), round(v, 4))))
            tris_rec.append(rec)
        if not tris_rec:
            continue

        export_body_part(part_name, drive_bone, tris_rec, tuple(origin_off_rage), tex_group)

    if not harbinger:
        # Two fixed muzzles at the arm ports, riding FrontClav (its bind-aligned frame, as its parts)
        px, py, pz = SOVEREIGN_PORT_320
        for key, sx in (("L", -1.0), ("R", 1.0)):
            m = (round(sx * px * hscale, 3), round(py * hscale, 3), round(pz * hscale, 3))
            gen_projectors[key] = {"pivot": m, "axis": (0.0, 1.0, 0.0), "muzzle": m, "index": None}
        meta["guns_on_fc_clav_m"] = {k: list(g["muzzle"]) for k, g in gen_projectors.items()}
        print(f"\nSovereign's guns at the arm ports (FrontClav-local): {meta['guns_on_fc_clav_m']}")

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

    beam_mesh = make_molten_beam_mesh(length=BEAM_SEG_LEN_M, radius=BEAM_R_M)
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
    write_shape(os.path.join(os.path.dirname(args.anims), profile["shape"]), gen_parts)
    print(f"\nWrote rig metadata -> {args.meta}")


if __name__ == "__main__":
    main()
