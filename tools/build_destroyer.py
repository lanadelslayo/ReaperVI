"""Destroyer-class Reaper (ME3's "NKDa" destroyer, the one without the cannon on its back).

Called by `build_reaper_props.py --class destroyer`; it reuses that module's prop writers, texture
encoder and collision fitter, passed in as `B`.

Source: four skeletal meshes that share one 200-bone skeleton (body + shell + head, front legs,
back legs, cables), extracted by umodel from BioD_Gth002_999Reaper.pcc, and BioWare's own animations
from BioD_Kro002_875Reaper.pcc (CB_Idle, CB_Walk, CB_Fire). ME3 builds this Reaper facing -X; it is
turned 180 degrees about Z here so it faces +X like Sovereign, then goes through the usual
UE3 -> RAGE mapping (RAGE +Y forward).

Rig: the first 14 pose slots match Sovereign's bank, so the plugin's player, IK and rig code apply:
  0 body (Pelvis)   1 head (Head: the shell and the laser projector)   then per leg (FL, FR, BL, BR)
  hip (LegBase), up (LegMid), lo (LegTip, the shin). Slots 14-37 are the head's moving parts:
  the four armoured face plates that cover the projector (8 slots: the top plates are one piece each,
  the bottom plates three) and the mouth (mouthBase and its five three-segment claws, 16 slots).
  Slots 38-81 are the feet, 11 each (`FOOT_PARTS`): the two big claws it stands on, the dew claw and
  the pistons that work the big claws.
  Every other bone is folded rigidly into the nearest slot bone above it, in the shape it has in
  CB_Idle frame 0.

The face plates never move in CB_Idle, CB_Walk or CB_Fire: ME3 swings them open with the separate
CB_OpenMouthPose. That pose is baked as an 11-frame open clip (each plate bone's local transform
eased from CB_Idle frame 0 to the open pose, then FK, so the hinges stay put). The plugin plays it
while the projector charges and fires, and plays CB_Fire's claw motion on the mouth.

Each slot's triangles are exported once per ME3 texture (shell, head, leg, foot): a prop has one
diffuse texture, and the shell and foot UVs tile past 0..1, so an atlas would not do.

The laser projector is the 504-triangle `RPR_BOS_Emis_MAT_1a` ring deep in the lower front of the
head, behind the face plates. It becomes a self-lit body part on the head; the beam leaves its front
face straight ahead of the head once the plates are open (ray-tested 2026-12-22: nothing of the
Destroyer comes within 25 m of the beam axis in any CB_Fire frame with the plates open).

Animations go to `src/reaper_des_anims.bin` (format RVI6: RVI2 plus the leg chains, CB_Fire, the
head's child slots, the plate slots, the open-plates clip, the unfold clip and the feet).

ME3 has no flight or landing animation for the Destroyer. Its folded flight pose here takes the legs
of Rannoch's `Idle_In_Hole` (`RPR_BOS_Gth002`, BioD_Gth002_220ReaperAwakes.pcc), where they are tucked
against the shell, on the upright `CB_Idle` body; the unfold clip eases each leg bone's local
transform from that fold to `CB_Idle` frame 0. Without that animation set, the old landing pose
(legs swung out 34 degrees at the hips) is used and the clip is left empty.
"""
import math
import os
import statistics
import struct

# Extracted ME3 assets (personal copies; never redistributed): umodel's output folder, which
# --destroyer-dir overrides (setup_reaper.py passes its own)
DES_ROOT = r"G:\Game Modding\_me3_reaper_extract\umodel_out"


def des_paths(root):
    """(mesh dir, texture dir, animation set) under a umodel output folder."""
    root = root or DES_ROOT
    return (os.path.join(root, "BioD_Gth002_999Reaper", "SkeletalMesh3"),
            os.path.join(root, "BioD_Gth002_999Reaper", "Texture2D"),
            os.path.join(root, "BioD_Kro002_875Reaper", "AnimSet", "BioAnimSetData_5.psa"))


def des_fold_psa(root):
    """Rannoch's Destroyer animation set (for `Idle_In_Hole`), in either umodel output layout, or None."""
    root = root or DES_ROOT
    for p in (os.path.join(root, "BioD_Gth002_220ReaperAwakes", "AnimSet", "RPR_BOS_Gth002.psa"),
              os.path.join(root, "BioD_Gth002_220ReaperAwakes", "BioD_Gth002_220ReaperAwakes", "AnimSet", "RPR_BOS_Gth002.psa")):
        if os.path.isfile(p):
            return p
    return None


def des_fight_psas(root):
    """Rannoch's end: its three animation sets with the hits, the knock-down and the death, or None."""
    d = os.path.join(root or DES_ROOT, "BioD_Gth002_320ReaperDeath", "AnimSet")
    p = [os.path.join(d, n + ".psa") for n in ("BioAnimSetData_5", "RPR_BOS_Gth002", "ReaperBossA1")]
    return p if all(os.path.isfile(q) for q in p) else None


# The fight clips at the end of the bank: (tag, animation set, sequence). Rannoch's death is two camera
# shots, each somewhere else in the level: `death_frames` joins them.
FIGHT_CLIPS = [(b"HIT1", 0, "CB_HitReact"), (b"HIT2", 0, "CB_HitReact2"), (b"DOWN", 1, "CB_OrbitalHit")]
DEATH_SHOTS = [("Gth002_QuarBomb_7", None), ("Gth002_QuarBomb_8", 160)]
HULL_DIGS_IN_M = 7.0     # how deep the lowest plate of its hull may lie in the ground (the rest then rests on it)
DEATH_JOIN = 6          # frames of the bank over which the second shot takes over

DES_MESHES = ["RPR_BOS_NKDa_MDL", "RPR_BOS_Leg_F_NKDa_MDL", "RPR_BOS_Leg_R_NKDa_MDL", "RPR_BOS_Tubes_NKDa_MDL"]

RZ180 = (0.0, 0.0, 1.0, 0.0)

# (part name, slot bone). Pose index = list position.
SLOTS = [
    ("body", "Pelvis"),
    ("head", "Head"),
    ("fl_hip", "FrontL_LegBase"), ("fl_up", "FrontL_LegMid"), ("fl_lo", "FrontL_LegTip"),
    ("fr_hip", "FrontR_LegBase"), ("fr_up", "FrontR_LegMid"), ("fr_lo", "FrontR_LegTip"),
    ("bl_hip", "BackL_LegBase"), ("bl_up", "BackL_LegMid"), ("bl_lo", "BackL_LegTip"),
    ("br_hip", "BackR_LegBase"), ("br_up", "BackR_LegMid"), ("br_lo", "BackR_LegTip"),
    # 14-21: face plates over the projector (top: one piece each; bottom: shoulder, elbow, tip)
    ("plate_tl", "TopL_FacePlate_Tip"), ("plate_tr", "TopR_FacePlate_Tip"),
    ("plate_bl_sh", "BottomL_FacePlate_Shoulder"), ("plate_bl_el", "BottomL_FacePlate_Elbow"),
    ("plate_bl_tip", "BottomL_FacePlate_Tip"),
    ("plate_br_sh", "BottomR_FacePlate_Shoulder"), ("plate_br_el", "BottomR_FacePlate_Elbow"),
    ("plate_br_tip", "BottomR_FacePlate_Tip"),
    # 22-37: the mouth (the head proper, below the plates) and its five claws
    ("mouth", "mouthBase"),
] + [(f"claw_{c}_{seg}", f"{bone}_MouthClaw{seg.capitalize()}")
     for c, bone in (("c", "Center"), ("tl", "TopL"), ("tr", "TopR"), ("bl", "BottomL"), ("br", "BottomR"))
     for seg in ("base", "elbow", "tip")]
HEAD_SLOT = 1
HEAD_KIDS = list(range(14, len(SLOTS)))           # slots carried by the head
# 38-81: each foot's moving parts, all carried by its shin (LegTip): the two big claws it stands on
# (F and R, a hinge piece and the claw), the three-piece dew claw, and the two hydraulic pistons that
# work the big claws (cylinder on the shin, rod on the claw: the left one on R, the right one on F)
FOOT_PARTS = [("cf_base", "PincherFBase"), ("cf_tip", "PincherFTip"), ("cr_base", "PincherRBase"), ("cr_tip", "PincherRTip"),
              ("dew_base", "PincherBase"), ("dew_elbow", "PincherElbow"), ("dew_tip", "PincherTip"),
              ("cyl_l", "LegTip_LPiston"), ("cyl_r", "LegTip_RPiston"),
              ("rod_l", "LegTip_LPistonRod"), ("rod_r", "LegTip_RPistonRod")]
FOOT_SLOT0 = len(SLOTS)
SLOTS += [(f"{leg}_{part}", f"{bone}_{pb}") for leg, bone in (("fl", "FrontL"), ("fr", "FrontR"), ("bl", "BackL"), ("br", "BackR"))
          for part, pb in FOOT_PARTS]
PLATE_SLOTS = [i for i, (n, _) in enumerate(SLOTS) if n.startswith("plate_")]
OPEN_FRAMES = 11
# Leg chains in the plugin's order (0 = front centre, which the Destroyer lacks, then FL, FR, BL, BR):
# (up slot, lo slot). The IK swings LegMid about its joint and LegTip about the knee at its top.
LEG_CHAINS = [None, (3, 4), (6, 7), (9, 10), (12, 13)]
LEG_SLOTS = {2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13}


SHIN_SLOT = {1: 4, 2: 7, 3: 10, 4: 13}   # each leg's shin (LegTip)


def foot_slot(k, part):
    """Slot of leg chain `k`'s (1-4) foot part, by its index in FOOT_PARTS."""
    return FOOT_SLOT0 + (k - 1) * len(FOOT_PARTS) + part


CLAW_F_TIP, CLAW_R_TIP = 1, 3
# The big claws have a leg capsule each (beam tests, breaking into buildings), like the leg parts
CLAW_CAPSULE_SLOTS = [foot_slot(k, c) for k in (1, 2, 3, 4) for c in (CLAW_F_TIP, CLAW_R_TIP)]
HIP_BONES = {"FrontL_LegBase": +1, "FrontR_LegBase": -1, "BackL_LegBase": +1, "BackR_LegBase": -1}
LANDING_HIP_DEG = 34.0   # landing pose without the fold: each leg swung up and out at its hip
FOLD_FRAMES = 32         # unfold clip: folded (frame 0) to CB_Idle frame 0
LEG_PREFIXES = ("FrontL_", "FrontR_", "BackL_", "BackR_")
# The unfold is staggered so it doesn't look mechanical (the user found the first, all-joints-at-once
# version stiff, 2026-12-22). Each joint starts after the one above it, by its depth in the leg (0 hip
# LegBase, 1 knee LegMid, 2 shin LegTip, 3 and deeper the foot, claws, pistons and wires). The hind
# legs lead, because a nose-up Destroyer lands on them first, and left leads right a little. Each
# joint then overshoots and settles: e(x) = smoothstep(x) + overshoot x sin(pi x) x x^2, which ends at
# exactly 1, so the clip still ends on CB_Idle frame 0.
UNFOLD_DEPTH_DELAY = (0.0, 0.10, 0.20, 0.30)
UNFOLD_LEG_DELAY = {"BackL_": 0.0, "BackR_": 0.03, "FrontL_": 0.08, "FrontR_": 0.11}
UNFOLD_OVERSHOOT = (0.10, 0.22, 0.22, 0.35)

# ME3 material -> texture group
TEX_GROUPS = {"Shell": "shell", "Head": "head", "Leg": "leg", "Foot": "foot", "Emis": "emis"}
ANIM_FPS = 15.0          # 10 until 2026-12-23: the claws turn over 100 degrees in under a second
# Beam rod length. The rig pulls a beam shorter than one rod back behind the muzzle so its end lands
# on the target; Sovereign's 220 m rods hide that in its 640 m hull, but the Destroyer's beams are
# often ~100 m, so 220 m rods stuck ~120 m out of its back (seen in game 2026-12-22). 20 m rods
# (14 per beam at 280 m) leave at most 20 m behind the muzzle, inside the head.
DES_BEAM_SEG_LEN_M = 20.0
# The charged shot's beam is this many times as thick as the ordinary one
DES_CHARGED_WIDTH = 2.2


def flip_p(p):
    return (-p[0], -p[1], p[2])


def read_matt(path):
    data = open(path, "rb").read()
    off = 0
    while off + 32 <= len(data):
        cid, _, dsz, cnt = struct.unpack_from("<20sIII", data, off)
        off += 32
        if cid.startswith(b"MATT0000"):
            return [data[off + i * dsz:off + i * dsz + 64].split(b"\0")[0].decode() for i in range(cnt)]
        off += dsz * cnt
    return []


def tex_group(mat_name):
    for k, g in TEX_GROUPS.items():
        if mat_name.startswith(f"RPR_BOS_{k}_"):
            return g
    return None


class Skeleton:
    """Bind pose and FK for the Destroyer, already turned to face +X."""

    def __init__(self, B, bones, rwp, rwr):
        self.B = B
        self.bones = bones
        self.names = [b[0] for b in bones]
        self.idx = {n: i for i, n in enumerate(self.names)}
        self.rwp = [flip_p(p) for p in rwp]
        self.rwr = [B.qnorm(B.qmul(RZ180, q)) for q in rwr]

    def local(self, psa, frame, i):
        """Bone `i`'s local (rotation, translation) at `frame` (its bind pose if the PSA leaves it out)."""
        B = self.B
        data, ko, bc, amap, _ = psa
        bn, par, rq, rp = self.bones[i]
        ai = amap.get(bn)
        if ai is None:
            return rq, rp
        px, py, pz, qx, qy, qz, qw, _ = struct.unpack_from("<8f", data, ko + (frame * bc + ai) * 32)
        if i > 0:
            qx, qy, qz = -qx, -qy, -qz
        return B.qnorm((qx, qy, qz, qw)), (px, py, pz)

    def fk(self, psa, frame, extra=None, override=None):
        """World transforms at `frame` (turned). Bones the PSA leaves out keep their bind-pose
        local transform. `extra`: {bone: world rotation applied after its own} (children follow).
        `override`: {bone index: local (rotation, translation)} used instead of the frame's."""
        B = self.B
        wp, wr = [], []
        for i, (bn, par, rq, rp) in enumerate(self.bones):
            q, p = override[i] if override and i in override else self.local(psa, frame, i)
            if i == 0:
                wp.append(p)
                wr.append(q)
            else:
                r = B.qrot(wr[par], p)
                wp.append(tuple(wp[par][k] + r[k] for k in range(3)))
                wr.append(B.qnorm(B.qmul(wr[par], q)))
            if extra and bn in extra:
                wr[i] = B.qnorm(B.qmul(extra[bn], wr[i]))
        return [flip_p(p) for p in wp], [B.qnorm(B.qmul(RZ180, q)) for q in wr]


def slot_of_bone(skel):
    """Each bone's slot: the nearest slot bone at or above it (else the body)."""
    slot_bones = {bone: i for i, (_, bone) in enumerate(SLOTS)}
    out = []
    for i in range(len(skel.bones)):
        j = i
        while True:
            name = skel.names[j]
            if name in slot_bones:
                out.append(slot_bones[name])
                break
            if j == 0:
                out.append(0)
                break
            j = skel.bones[j][1]
    return out


def build(args, B, profile):
    """Builds the Destroyer's props, textures, part table and animation bank."""
    mesh_dir, tex_dir, psa_path = des_paths(args.destroyer_dir)

    # ---- 1. Meshes (merged; one skeleton) ----
    mesh_pts, mesh_wedges, mesh_faces = [], [], []
    skel = None
    for m in DES_MESHES:
        path = os.path.join(mesh_dir, m + ".psk")
        pts, wedges, faces, bones, rwp, rwr, best_w = B.parse_psk(path)
        mats = read_matt(path)
        if skel is None:
            skel = Skeleton(B, bones, rwp, rwr)
        elif [b[0] for b in bones] != skel.names:
            raise SystemExit(f"{m}: its skeleton differs from {DES_MESHES[0]}")
        base_p, base_w = len(mesh_pts), len(mesh_wedges)
        for i, p in enumerate(pts):
            mesh_pts.append((flip_p(p), best_w[i][1] if i in best_w else 0))
        for pidx, u, v, _ in wedges:
            mesh_wedges.append((base_p + pidx, u, v))
        for a, b, c, mi in faces:
            g = tex_group(mats[mi]) if mi < len(mats) else None
            if g is None:
                continue  # LOD materials
            mesh_faces.append((base_w + a, base_w + b, base_w + c, g))
    print(f"Destroyer: {len(mesh_pts)} points, {len(mesh_faces)} triangles, {len(skel.names)} bones")

    z_min = min(p[0][2] for p in mesh_pts)
    z_max = max(p[0][2] for p in mesh_pts)
    scale = args.height / (z_max - z_min)      # cm -> m
    hs = args.height / 320.0                    # class scale against the 320 m constants
    print(f"Raw destroyer Z=[{z_min:.1f}, {z_max:.1f}] -> scale={scale:.6f} -> {args.height:.1f} m tall")

    psa = B.parse_psa(psa_path)
    seqs = psa[4]
    for need in ("CB_Idle", "CB_Walk", "CB_Fire", "CB_OpenMouthPose"):
        if need not in seqs:
            raise SystemExit(f"{psa_path}: no {need}")

    slot_b = slot_of_bone(skel)
    slot_bi = [skel.idx[bone] for _, bone in SLOTS]
    idle0_wp, idle0_wr = skel.fk(psa, seqs["CB_Idle"]["first"])

    def dq(wr, bi):
        return B.qnorm(B.qmul(wr[bi], B.qconj(skel.rwr[bi])))

    # ---- 2. Fold every point into its slot bone's bind frame, in its CB_Idle frame 0 shape ----
    folded = []
    for p, bi in mesh_pts:
        si = slot_b[bi]
        sb = slot_bi[si]
        if bi == sb:
            folded.append((p, si))
            continue
        # p at idle0 (carried by its own bone), then back into the slot bone's bind frame
        v = B.qrot(dq(idle0_wr, bi), tuple(p[k] - skel.rwp[bi][k] for k in range(3)))
        p_idle = tuple(idle0_wp[bi][k] + v[k] for k in range(3))
        w = B.qrot(B.qconj(dq(idle0_wr, sb)), tuple(p_idle[k] - idle0_wp[sb][k] for k in range(3)))
        folded.append((tuple(skel.rwp[sb][k] + w[k] for k in range(3)), si))

    # ---- 3. Feet: where the two big claws' points stand ----
    # ME3's planted feet stand on the points of their two big claws, 18.7 m apart: through CB_Walk's
    # stance the point midway between them keeps its height to a few centimetres and moves in a straight
    # line. (Until 2026-12-23 the claws were folded into the shin and the foot was the lowest of their
    # points at idle0, which ME3 doesn't hold still, so the walk seemed to slip and to float.)
    def idle_pos(si, p_bind):
        sb = slot_bi[si]
        v = B.qrot(dq(idle0_wr, sb), tuple(p_bind[k] - skel.rwp[sb][k] for k in range(3)))
        return tuple(idle0_wp[sb][k] + v[k] for k in range(3))

    def carried(wp, wr, p, bi):
        v = B.qrot(dq(wr, bi), tuple(p[k] - skel.rwp[bi][k] for k in range(3)))
        return tuple(wp[bi][k] + v[k] for k in range(3))

    claw_pt = {}    # (leg chain, claw slot part) -> (bone, its point in the bind pose)
    for k in (1, 2, 3, 4):
        for part in (CLAW_F_TIP, CLAW_R_TIP):
            sb = slot_bi[foot_slot(k, part)]
            o = skel.rwp[sb]
            claw_pt[k, part] = (sb, max((p for p, bi in mesh_pts if bi == sb), key=lambda p: math.dist(p, o)))

    def claw_points(wp, wr, k):
        return [carried(wp, wr, claw_pt[k, part][1], claw_pt[k, part][0]) for part in (CLAW_F_TIP, CLAW_R_TIP)]

    walk_info = seqs["CB_Walk"]
    walk_fk = [skel.fk(psa, walk_info["first"] + k) for k in range(walk_info["frames"])]
    # The foot point on the shin: the mean, over the planted frames, of the midpoint in the shin's frame
    foot_bind, spread = {}, {}
    for k in (1, 2, 3, 4):
        sb = slot_bi[LEG_CHAINS[k][1]]
        tips = [claw_points(wp, wr, k) for wp, wr in walk_fk]
        gaps = [math.dist(*t) for t in tips]
        spread[k] = statistics.median(sorted(gaps)[len(gaps) // 2:])
        zs = sorted((t[0][2] + t[1][2]) / 2 for t, g in zip(tips, gaps) if g > 0.99 * spread[k])
        z_mid = zs[len(zs) // 2]
        acc, cnt = [0.0, 0.0, 0.0], 0
        for (wp, wr), t, g in zip(walk_fk, tips, gaps):
            m = tuple((t[0][j] + t[1][j]) / 2 for j in range(3))
            if g < 0.99 * spread[k] or abs(m[2] - z_mid) > 40.0:
                continue
            w = B.qrot(B.qconj(dq(wr, sb)), tuple(m[j] - wp[sb][j] for j in range(3)))
            acc = [acc[j] + w[j] for j in range(3)]
            cnt += 1
        foot_bind[k] = tuple(skel.rwp[sb][j] + acc[j] / cnt for j in range(3))
    # Ground level: the lowest foot in CB_Idle frame 0 (its front left one is held about 2 m up there)
    feet_idle = {k: tuple((a + b) / 2 for a, b in zip(*claw_points(idle0_wp, idle0_wr, k))) for k in (1, 2, 3, 4)}
    ground_z = min(f[2] for f in feet_idle.values())
    ref_x = sum(f[0] for f in feet_idle.values()) / 4.0
    ref_y = sum(f[1] for f in feet_idle.values()) / 4.0
    print("Feet at CB_Idle frame 0 (m, turned): " + ", ".join(
        f"{['', 'FL', 'FR', 'BL', 'BR'][k]} ({(f[0]-ref_x)*scale:.1f}, {(f[1]-ref_y)*scale:.1f}, {(f[2]-ground_z)*scale:.2f}), claws {spread[k]*scale:.1f} m apart"
        for k, f in feet_idle.items()))

    # Foot point in the lo slot's bind frame (RAGE m at 320 m) for the plugin's leg chains
    chains = []
    for k in range(5):
        kk = k if LEG_CHAINS[k] else 1
        up_si, lo_si = LEG_CHAINS[kk]
        o = skel.rwp[slot_bi[lo_si]]
        chains.append((up_si, lo_si, B.ue3_to_rage_vec(tuple((foot_bind[kk][j] - o[j]) * scale / hs for j in range(3)))))

    # ---- 4. Animation bank ----
    def pose_of(wp, wr):
        out = []
        for si, bi in enumerate(slot_bi):
            p = ((wp[bi][0] - ref_x) * scale, (wp[bi][1] - ref_y) * scale, (wp[bi][2] - ground_z) * scale)
            out.append((B.ue3_to_rage_vec(p), B.ue3_to_rage_quat(dq(wr, bi))))
        return out

    def foot_world(wp, wr, k):
        sb = slot_bi[LEG_CHAINS[k][1]]
        v = B.qrot(dq(wr, sb), tuple(foot_bind[k][j] - skel.rwp[sb][j] for j in range(3)))
        return tuple(wp[sb][j] + v[j] for j in range(3))

    def frames(seq):
        info = seqs[seq]
        step = max(1, int(round(info["rate"] / ANIM_FPS)))
        return info, step, list(range(0, info["frames"], step))

    idle_info, step, ks = frames("CB_Idle")
    idle_frames = [pose_of(*skel.fk(psa, idle_info["first"] + k)) for k in ks]

    extra = {bn: B.qaxis_angle((1.0, 0.0, 0.0), math.radians(LANDING_HIP_DEG) * sg) for bn, sg in HIP_BONES.items()}
    landing = pose_of(*skel.fk(psa, idle_info["first"], extra))

    # Flight fold and unfold clip (see the module docstring)
    unfold_frames = []
    fold_path = des_fold_psa(args.destroyer_dir)
    if fold_path:
        fpsa = B.parse_psa(fold_path)
        if "Idle_In_Hole" not in fpsa[4]:
            raise SystemExit(f"{fold_path}: no Idle_In_Hole")
        f_hole = fpsa[4]["Idle_In_Hole"]["first"]
        leg_bones = [i for i, n in enumerate(skel.names) if n.startswith(LEG_PREFIXES) and n in fpsa[3]]

        def leg_depth(i):
            d, j = 0, skel.bones[i][1]
            while j >= 0 and skel.names[j].startswith(LEG_PREFIXES):
                d, j = d + 1, skel.bones[j][1]
            return min(d, 3)

        span = 1.0 - max(UNFOLD_DEPTH_DELAY) - max(UNFOLD_LEG_DELAY.values())
        timing = {}
        for i in leg_bones:
            dep = leg_depth(i)
            leg = next(pf for pf in LEG_PREFIXES if skel.names[i].startswith(pf))
            timing[i] = (UNFOLD_DEPTH_DELAY[dep] + UNFOLD_LEG_DELAY[leg], UNFOLD_OVERSHOOT[dep])
        for k in range(FOLD_FRAMES):
            u = k / (FOLD_FRAMES - 1)          # 0 folded, 1 standing (the plugin eases it)
            ov = {}
            for i in leg_bones:
                delay, over = timing[i]
                x = min(1.0, max(0.0, (u - delay) / span))
                e = x * x * (3.0 - 2.0 * x) + over * math.sin(math.pi * x) * x * x
                (q0, p0), (q1, p1) = skel.local(fpsa, f_hole, i), skel.local(psa, idle_info["first"], i)
                ov[i] = (qslerp(B, q0, q1, e), tuple(p0[j] + (p1[j] - p0[j]) * e for j in range(3)))
            unfold_frames.append(pose_of(*skel.fk(psa, idle_info["first"], override=ov)))
        landing = unfold_frames[0]
        print(f"Flight fold: {len(leg_bones)} leg bones from Idle_In_Hole ({os.path.basename(fold_path)}), "
              f"{FOLD_FRAMES}-frame staggered unfold clip (depths {sorted(set(leg_depth(i) for i in leg_bones))})")
    else:
        print("Flight fold: RPR_BOS_Gth002.psa not found, keeping the 34-degree landing pose and no unfold clip")

    raw = [(wp, wr, {kk: foot_world(wp, wr, kk) for kk in (1, 2, 3, 4)}) for wp, wr in walk_fk]
    nf = walk_info["frames"]
    # Each foot's height by its real claw points, its planted height, and when it lifts and lands
    mid_z, plant_z, lift_land = {}, {}, {}
    for kk in (1, 2, 3, 4):
        tips = [claw_points(wp, wr, kk) for wp, wr in walk_fk]
        mid_z[kk] = [((t[0][2] + t[1][2]) / 2 - ground_z) * scale for t in tips]
        open_z = sorted(z for z, t in zip(mid_z[kk], tips) if math.dist(*t) > 0.99 * spread[kk])
        plant_z[kk] = open_z[len(open_z) // 2]
        top = max(range(nf), key=lambda k: mid_z[kk][k])
        k = top
        while mid_z[kk][(k - 1) % nf] > plant_z[kk] + 0.6:
            k -= 1
        j = top
        while mid_z[kk][j % nf] > plant_z[kk] + 0.6:
            j += 1
        lift_land[kk] = ((k % nf) / nf, (j % nf) / nf)
    # CB_Walk stands about 2.4 m higher than CB_Idle: lower it so both stand on the same ground
    walk_dz = sum(plant_z.values()) / len(plant_z)
    # Body speed per frame. The feet work in diagonal pairs, and a pair that has done its push hangs
    # still under the body for a moment before it lifts; the pair that is pushing carries the body. So
    # the speed is that of the faster pair (the mean of its planted feet).
    vels = []
    for k in range(nf):
        pair = []
        for legs in ((1, 4), (2, 3)):
            dxs = [(raw[k][2][kk][0] - raw[(k + 1) % nf][2][kk][0]) * scale * walk_info["rate"] for kk in legs
                   if mid_z[kk][k] < plant_z[kk] + 0.6 and mid_z[kk][(k + 1) % nf] < plant_z[kk] + 0.6]
            if dxs:
                pair.append(sum(dxs) / len(dxs))
        vels.append(max([0.0] + pair))
    stomps = []
    for kk in (1, 2, 3, 4):
        f = raw[int(round(lift_land[kk][1] * nf)) % nf][2][kk]
        loc = B.ue3_to_rage_vec(((f[0] - ref_x) * scale, (f[1] - ref_y) * scale, 0.0))
        stomps.append((lift_land[kk][1] * nf / walk_info["rate"], LEG_CHAINS[kk][1], loc))
    stomps.sort()
    walk_frames = []
    _, wstep, wks = frames("CB_Walk")
    for k in wks:
        v = vels[k:k + wstep]
        pose = [((p[0], p[1], p[2] - walk_dz), q) for p, q in pose_of(raw[k][0], raw[k][1])]
        walk_frames.append((sum(v) / len(v), pose))
    # Light 1-2-1 smoothing of the per-frame speed (looped): same slip, steadier body
    nw = len(walk_frames)
    walk_frames = [((walk_frames[(k - 1) % nw][0] + 2.0 * walk_frames[k][0] + walk_frames[(k + 1) % nw][0]) / 4.0, walk_frames[k][1])
                   for k in range(nw)]
    fire_info, fstep, fks = frames("CB_Fire")
    fire_frames = [pose_of(*skel.fk(psa, fire_info["first"] + k)) for k in fks]

    # Open-plates clip: every face-plate bone (hinges included) eased from CB_Idle frame 0 to
    # CB_OpenMouthPose by its local transform, then FK, so each plate swings about its own hinge.
    f_closed, f_open = idle_info["first"], seqs["CB_OpenMouthPose"]["first"]
    plate_bones = [i for i, n in enumerate(skel.names) if "FacePlate" in n]
    open_frames = []
    for k in range(OPEN_FRAMES):
        u = k / (OPEN_FRAMES - 1)
        ov = {}
        for i in plate_bones:
            (q0, p0), (q1, p1) = skel.local(psa, f_closed, i), skel.local(psa, f_open, i)
            ov[i] = (qslerp(B, q0, q1, u), tuple(p0[j] + (p1[j] - p0[j]) * u for j in range(3)))
        open_frames.append(pose_of(*skel.fk(psa, f_closed, override=ov)))

    # Rannoch's hits, knock-down and death
    def death_frames(psa):
        """The two shots of its death as one, turned to face ahead and stood where CB_Idle stands."""
        out = []
        for seq, last in DEATH_SHOTS:
            info = psa[4][seq]
            step = max(1, int(round(info["rate"] / ANIM_FPS)))
            fks = [skel.fk(psa, info["first"] + k) for k in range(0, min(info["frames"], last or 10 ** 9), step)]
            feet = {k: tuple((a + b) / 2 for a, b in zip(*claw_points(*fks[0], k))) for k in (1, 2, 3, 4)}
            fwd = [feet[1][j] + feet[2][j] - feet[3][j] - feet[4][j] for j in (0, 1)]
            back = B.qaxis_angle((0.0, 0.0, 1.0), -math.atan2(fwd[1], fwd[0]))
            low = min(f[2] for f in feet.values())
            if out:
                # It goes on from where the first shot left its body
                at = B.qrot(back, fks[0][0][skel.idx["Pelvis"]])
                was = out[-DEATH_JOIN][0][skel.idx["Pelvis"]]
                by = (was[0] - at[0], was[1] - at[1], ground_z - low)
            else:
                mid = B.qrot(back, tuple(sum(f[j] for f in feet.values()) / 4 for j in range(3)))
                by = (ref_x - mid[0], ref_y - mid[1], ground_z - low)
            shot = []
            for wp, wr in fks:
                moved = [B.qrot(back, p) for p in wp]
                shot.append(([tuple(p[j] + by[j] for j in range(3)) for p in moved], [B.qnorm(B.qmul(back, q)) for q in wr]))
            for i in range(DEATH_JOIN if out else 0):
                (p0, q0), (p1, q1), t = out[i - DEATH_JOIN], shot[i], (i + 1) / (DEATH_JOIN + 1)
                shot[i] = ([tuple(a[j] + (b[j] - a[j]) * t for j in range(3)) for a, b in zip(p0, p1)],
                           [qslerp(B, a, b, t) for a, b in zip(q0, q1)])
            out = (out[:-DEATH_JOIN] if out else []) + shot
        return [pose_of(wp, wr) for wp, wr in out]

    # ME3's ground isn't flat: knocked down, its hull lay up to 14 m in ours. The outermost points of the hull
    # and head pieces tell how deep, and the whole pose is raised by that, less a little it may dig in
    outer = []
    for si in range(len(SLOTS)):
        if si in LEG_SLOTS or si >= FOOT_SLOT0:
            continue            # (the feet are put on the ground in the game)
        o = skel.rwp[slot_bi[si]]
        mine = [B.ue3_to_rage_vec(tuple((p[k] - o[k]) * scale for k in range(3))) for p, own in folded if own == si]
        far = set()
        for i in range(60):     # evenly spread directions
            z = 1 - (2 * i + 1) / 60
            r, a = math.sqrt(1 - z * z), i * 2.399963
            d = (r * math.cos(a), r * math.sin(a), z)
            if mine:
                far.add(max(mine, key=lambda p: p[0] * d[0] + p[1] * d[1] + p[2] * d[2]))
        outer.append((si, far))

    def raised(poses):
        lift = []
        for f in poses:
            low = 0.0
            for si, far in outer:
                (_, _, pz), (x, y, z, w) = f[si]
                row = (2 * (x * z - w * y), 2 * (y * z + w * x), 1 - 2 * (x * x + y * y))
                low = min([low] + [pz + row[0] * p[0] + row[1] * p[1] + row[2] * p[2] for p in far])
            lift.append(max(0.0, -low - HULL_DIGS_IN_M))
        n = len(poses)
        most = [max(lift[max(0, i - 2):i + 3]) for i in range(n)]
        even = [sum(most[max(0, i - 3):i + 4]) / len(most[max(0, i - 3):i + 4]) for i in range(n)]
        return [[((p[0], p[1], p[2] + up), q) for p, q in f] for f, up in zip(poses, even)], max(even)

    fights = []
    fight_paths = des_fight_psas(args.destroyer_dir)
    if fight_paths:
        sets = [B.parse_psa(p) for p in fight_paths]
        for tag, which, seq in FIGHT_CLIPS:
            info = sets[which][4][seq]
            step = max(1, int(round(info["rate"] / ANIM_FPS)))
            fights.append((tag, [pose_of(*skel.fk(sets[which], info["first"] + k)) for k in range(0, info["frames"], step)]))
        fights.append((b"DEAD", death_frames(sets[2])))
        for i, (tag, poses) in enumerate(fights):
            poses, most = raised(poses)
            fights[i] = (tag, poses)
            print(f"{tag.decode()}: {len(poses)} frames, raised {most:.1f} m at most to keep its hull out of the ground")
    else:
        print("BioD_Gth002_320ReaperDeath not found: no hit, knock-down and death clips")

    avg_vel = sum(v for v, _ in walk_frames) / len(walk_frames)
    print(f"Walk: speed {avg_vel:.2f} m/s average; planted foot heights "
          + ", ".join(f"{['', 'FL', 'FR', 'BL', 'BR'][kk]} {plant_z[kk]:.2f} m" for kk in plant_z)
          + f"; {nf / walk_info['rate']:.2f} s cycle; walk lowered {walk_dz:.2f} m; feet up "
          + ", ".join(f"{['', 'FL', 'FR', 'BL', 'BR'][kk]} {a:.2f}-{b:.2f}" for kk, (a, b) in lift_land.items()))

    buf = bytearray()
    buf += struct.pack("<4sIfIIII", b"RVI6", len(SLOTS), ANIM_FPS, len(idle_frames), len(walk_frames), len(stomps), len(fire_frames))
    buf += struct.pack("<f", args.height)
    for up_si, lo_si, off in chains:
        buf += struct.pack("<IIi3f", up_si, lo_si, -1, *off)
    buf += struct.pack("<II", len(open_frames), len(HEAD_KIDS)) + struct.pack(f"<{len(HEAD_KIDS)}I", *HEAD_KIDS)
    buf += struct.pack("<I", len(PLATE_SLOTS)) + struct.pack(f"<{len(PLATE_SLOTS)}I", *PLATE_SLOTS)
    buf += struct.pack("<I", len(unfold_frames))
    # RVI6: per leg chain its foot parts' slots (FOOT_PARTS order), the two big claws' points in their
    # own slots' frames (m at 320 m) and when in the walk cycle (0..1) it lifts and lands
    buf += struct.pack("<I", len(FOOT_PARTS))
    for k in range(5):
        kk = k if LEG_CHAINS[k] else 1
        buf += struct.pack(f"<{len(FOOT_PARTS)}I", *(foot_slot(kk, i) for i in range(len(FOOT_PARTS))))
        for part in (CLAW_F_TIP, CLAW_R_TIP):
            sb, pt = claw_pt[kk, part]
            buf += struct.pack("<3f", *B.ue3_to_rage_vec(tuple((pt[j] - skel.rwp[sb][j]) * scale / hs for j in range(3))))
        buf += struct.pack("<2f", *lift_land[kk])

    def put(pose):
        nonlocal buf
        for p, q in pose:
            buf += struct.pack("<7f", p[0], p[1], p[2], q[0], q[1], q[2], q[3])

    put(landing)
    for f in idle_frames:
        put(f)
    for v, f in walk_frames:
        buf += struct.pack("<f", v)
        put(f)
    for t, si, loc in stomps:
        buf += struct.pack("<fI3f", t, si, *loc)
    for f in fire_frames:
        put(f)
    for f in open_frames:
        put(f)
    for f in unfold_frames:
        put(f)
    if fights:
        buf += struct.pack("<4sI", b"FGHT", len(fights))
        for tag, poses in fights:
            buf += struct.pack("<4sI", tag, len(poses))
            for f in poses:
                put(f)
    anims_path = os.path.join(os.path.dirname(args.anims), profile["anims"])
    open(anims_path, "wb").write(buf)
    print(f"Baked Destroyer animations -> {anims_path} ({len(buf):,} B): idle={len(idle_frames)}f, "
          f"walk={len(walk_frames)}f, fire={len(fire_frames)}f, open={len(open_frames)}f, unfold={len(unfold_frames)}f, stomps={len(stomps)}, "
          + "".join(f"{tag.decode()}={len(poses)}f, " for tag, poses in fights) + f"{len(SLOTS)} slots")

    # ---- 5. Parts: each triangle goes to the slot most of its corners belong to ----
    def rage_local(p, si):
        o = skel.rwp[slot_bi[si]]
        return B.ue3_to_rage_vec(tuple((p[k] - o[k]) * scale for k in range(3)))

    # A triangle's corners don't always follow the same bone. The ones that belong to another slot are
    # placed where they are in CB_Idle frame 0, not in the bind pose (its claws differ by 30 degrees)
    bent = 0

    def in_slot(pidx, si):
        """Point `pidx` in slot `si`'s bind frame."""
        p, own = folded[pidx]
        if own == si:
            return p
        q = idle_pos(own, p)
        sb = slot_bi[si]
        w = B.qrot(B.qconj(dq(idle0_wr, sb)), tuple(q[k] - idle0_wp[sb][k] for k in range(3)))
        return tuple(skel.rwp[sb][k] + w[k] for k in range(3))

    faces = []   # (slot, group, corners)
    for a, b, c, g in mesh_faces:
        recs = []
        for wi in (a, c, b):   # RAGE winding
            pidx, u, v = mesh_wedges[wi]
            recs.append((pidx, folded[pidx][1], (u, v), (pidx, round(u, 4), round(v, 4))))
        votes = [r[1] for r in recs]
        si = votes[0] if votes[0] in (votes[1], votes[2]) else votes[1]
        if g == "emis":
            si = HEAD_SLOT
        bent += any(v != si for v in votes)
        faces.append((si, g, recs))
    # A few triangles on a foot part in a texture of their own would be a whole prop: the shin takes them
    count = {}
    for si, g, _ in faces:
        count[(si, g)] = count.get((si, g), 0) + 1
    shin_of = {foot_slot(k, i): SHIN_SLOT[k] for k in (1, 2, 3, 4) for i in range(len(FOOT_PARTS))}
    groups = {}   # (slot, group) -> [tri rec]
    for si, g, recs in faces:
        if si in shin_of and count[(si, g)] < 20:
            si = shin_of[si]
        groups.setdefault((si, g), []).append([(rage_local(in_slot(pidx, si), si), uv, key) for pidx, _, uv, key in recs])
    print(f"{bent} of {len(mesh_faces)} triangles bridge two parts")

    # Geometry for the preview renders (tools/preview_destroyer.py); DES_PREVIEW_ONLY=1 stops here
    import pickle
    os.makedirs(args.dgtex_out, exist_ok=True)
    with open(os.path.join(args.dgtex_out, "des_preview.pkl"), "wb") as f:
        pickle.dump({"groups": {k: [[(v[0], v[1]) for v in t] for t in recs] for k, recs in groups.items()},
                     "slots": [n for n, _ in SLOTS]}, f)
    if os.environ.get("DES_PREVIEW_ONLY") == "1":
        print(f"Preview geometry -> {os.path.join(args.dgtex_out, 'des_preview.pkl')}")
        return

    # ---- 6. Textures and props ----
    dgtex_map = B.build_dgtex_suite(
        B.pathlib.Path(args.dgtex_out), B.pathlib.Path(args.dgtex_out) / "_png_work", destroyer_tex=tex_dir)
    donor_dr = open(B.DONOR_DR, "rb").read()
    donor_typ = open(B.DONOR_TYP, "rb").read()
    emissive_dr = B.load_emissive_donor(B.EMISSIVE_DONOR_DR)

    gen_parts, gen_capsules = [], []
    meta = {"height_m": args.height, "scale": scale, "base_walk_vel_mps": round(avg_vel, 3), "parts": {}}
    order = sorted(groups, key=lambda k: (k[0], ["shell", "head", "leg", "foot", "emis"].index(k[1])))
    emis_centre = None
    for si, g in order:
        tris_rec = groups[(si, g)]
        slot_name = SLOTS[si][0]
        if g == "emis":
            pts_ = [v[0] for t in tris_rec for v in t]
            c = tuple(round(sum(q[k] for q in pts_) / len(pts_), 3) for k in range(3))
            emis_centre = c
            m = B.vmesh.Mesh()
            for t in tris_rec:
                base = len(m.pos)
                a_, b_, c_ = (v[0] for v in t)
                u = [b_[k] - a_[k] for k in range(3)]
                w = [c_[k] - a_[k] for k in range(3)]
                n = (u[1] * w[2] - u[2] * w[1], u[2] * w[0] - u[0] * w[2], u[0] * w[1] - u[1] * w[0])
                ln = math.sqrt(sum(x * x for x in n)) or 1.0
                for v in t:
                    m.vert(tuple(v[0][k] - c[k] for k in range(3)), tuple(x / ln for x in n), v[1])
                m.tris.append((base, base + 1, base + 2))
                m.tris.append((base, base + 2, base + 1))   # both sides: it's seen past the open plates
            name = "reaper_des_projector_glow"
            meta["parts"][name] = B.export_emissive_mesh_to_rage(m, name, args.out, emissive_dr, donor_typ,
                                                                  emissive_tex=dgtex_map["beam_red"])
            gen_parts.append((name, B.mm3_64(name), si, c))
            continue
        subs = split_for_clusters(B, tris_rec, (0.0, 0.0, 0.0))
        for k_sub, (sub_tris, origin) in enumerate(subs):
            name = f"reaper_des_{g}_{slot_name}" + ("" if k_sub == 0 else f"_{chr(ord('b') + k_sub - 1)}")
            vmap, verts, uvs, tris = {}, [], [], []
            for rec in sub_tris:
                tri = []
                for vr, uv, key in rec:
                    if key not in vmap:
                        vmap[key] = len(verts)
                        verts.append(tuple(vr[k] - origin[k] for k in range(3)))
                        uvs.append(uv)
                    tri.append(vmap[key])
                tris.append(tuple(tri))
            mesh_obj = B.build_textured_warship_mesh(verts, uvs, tris)
            if len(mesh_obj.pos) > 65000:
                raise SystemExit(f"{name}: {len(mesh_obj.pos)} vertices, over the 16-bit index limit")
            info = B.export_mesh_to_rage(mesh_obj, name, args.out, donor_dr, donor_typ,
                                         diff_tex=dgtex_map[f"des_{g}_diff"], norm_tex=dgtex_map[f"des_{g}_norm"])
            info["slot"] = slot_name
            info["origin_on_bone_m"] = [round(x, 3) for x in origin]
            meta["parts"][name] = info
            gen_parts.append((name, B.mm3_64(name), si, origin))

    # Capsules fitted to each leg part (all its textures together), in its bone frame
    for si in sorted(LEG_SLOTS):
        whole = list({key: vr for (s2, g), recs in groups.items() if s2 == si and g != "emis"
                      for rec in recs for vr, _, key in rec}.values())
        gen_capsules.extend((si, a, b, r) for a, b, r in B.fit_capsules(whole))
    for si in CLAW_CAPSULE_SLOTS:
        whole = list({key: vr for (s2, g), recs in groups.items() if s2 == si for rec in recs for vr, _, key in rec}.values())
        gen_capsules.extend((si, a, b, r) for a, b, r in B.fit_capsules(whole, k=1))

    # ---- 7. Projector: the beam leaves the emitter's glowing face, which the open plates expose.
    # The muzzle is the area-weighted centre of the emitter triangles that face forward (normal
    # +Y > 0.3), 0.3 m out from it so the rod's end doesn't sink into the surface. The emitter is a
    # ring whose opening leans back at the bottom, so that centre sits low and deep in the housing;
    # the housing hides the beam's first metres from the side, as it should. (Until 2026-12-22 the
    # muzzle was pushed past the housing's rim, 2.9 m further forward and 0.5 m higher, and the user
    # saw the beam start "just above and just in front of the projector".)
    emis_tris = [[v[0] for v in t] for (si, g), recs in groups.items() if g == "emis" for t in recs]
    acc, area = [0.0, 0.0, 0.0], 0.0
    for p0, p1, p2 in emis_tris:
        e1 = [p1[k] - p0[k] for k in range(3)]
        e2 = [p2[k] - p0[k] for k in range(3)]
        n = (e1[1] * e2[2] - e1[2] * e2[1], e1[2] * e2[0] - e1[0] * e2[2], e1[0] * e2[1] - e1[1] * e2[0])
        a2 = math.sqrt(n[0] ** 2 + n[1] ** 2 + n[2] ** 2)
        if a2 < 1e-9 or n[1] / a2 <= 0.3:
            continue
        for k in range(3):
            acc[k] += a2 * (p0[k] + p1[k] + p2[k]) / 3.0
        area += a2
    face = tuple(acc[k] / area for k in range(3)) if area > 0 else emis_centre
    muzzle = (round(face[0], 3), round(face[1] + 0.3, 3), round(face[2], 3))
    print(f"Projector: emitter centre {[round(x, 2) for x in emis_centre]} on the head, glowing face centre "
          f"{[round(x, 2) for x in face]} ({area / 2:.1f} m2 facing forward); muzzle {list(muzzle)}")
    guns = [{"index": None, "pose_idx": 1, "pivot": list(muzzle), "axis": [0.0, 1.0, 0.0], "muzzle": list(muzzle)}]
    meta["gun_on_head_m"] = [round(x, 3) for x in muzzle]

    # ---- 8. Core glow and beam rods (shared props, Destroyer-sized) ----
    core_name, beam_name = "reaper_des_core", "reaper_des_beam"
    meta["parts"][core_name] = B.export_emissive_mesh_to_rage(
        B.make_projector_core_mesh(radius=1.85 * hs * 1.6, outward=True), core_name, args.out, emissive_dr, donor_typ,
        emissive_tex=dgtex_map["molten_diff"])
    meta["parts"][beam_name] = B.export_emissive_mesh_to_rage(
        B.make_molten_beam_mesh(length=DES_BEAM_SEG_LEN_M, radius=0.7 * hs * 1.6), beam_name, args.out, emissive_dr, donor_typ,
        emissive_tex=dgtex_map["beam_me3"])
    # Its charged shot's rods, thicker and twice as long (it is never fired at anything that near)
    charged_name = "reaper_des_beam_heavy"
    meta["parts"][charged_name] = B.export_emissive_mesh_to_rage(
        B.make_molten_beam_mesh(length=2 * DES_BEAM_SEG_LEN_M, radius=0.7 * hs * 1.6 * DES_CHARGED_WIDTH), charged_name,
        args.out, emissive_dr, donor_typ, emissive_tex=dgtex_map["beam_me3"])
    meta["beam_segment_length_m"] = DES_BEAM_SEG_LEN_M
    meta["leg_chains_320"] = [[a, b, [round(x, 3) for x in off]] for a, b, off in chains]

    import json
    with open(args.meta, "w", encoding="utf-8") as f:
        json.dump(meta, f, indent=2)
    B.write_parts_gen_rs(os.path.join(B._SRC_DIR, profile["gen_rs"]), "destroyer", args.height, gen_parts,
                         (core_name, B.mm3_64(core_name)), (beam_name, B.mm3_64(beam_name)), gen_capsules, guns, [],
                         beam_seg_len_m=DES_BEAM_SEG_LEN_M,
                         charged=(charged_name, B.mm3_64(charged_name), 2 * DES_BEAM_SEG_LEN_M, DES_CHARGED_WIDTH))
    B.write_shape(os.path.join(os.path.dirname(args.anims), profile["shape"]), gen_parts)
    print(f"\nWrote rig metadata -> {args.meta}")


def qslerp(B, a, b, t):
    d = sum(x * y for x, y in zip(a, b))
    if d < 0.0:
        b, d = tuple(-x for x in b), -d
    if d > 0.9995:
        return B.qnorm(tuple(x + (y - x) * t for x, y in zip(a, b)))
    th = math.acos(min(1.0, d))
    s0, s1 = math.sin((1 - t) * th) / math.sin(th), math.sin(t * th) / math.sin(th)
    return B.qnorm(tuple(s0 * x + s1 * y for x, y in zip(a, b)))


def split_for_clusters(B, tris_rec, origin, depth=0):
    """Splits a part that reaches past CLUSTER_SAFE_M from `origin` along its longest axis; each
    half gets its own origin at its bounding-box centre."""
    pts_ = [v[0] for t in tris_rec for v in t]
    lo = [min(q[k] for q in pts_) for k in range(3)]
    hi = [max(q[k] for q in pts_) for k in range(3)]
    reach = max(max(abs(lo[k] - origin[k]), abs(hi[k] - origin[k])) for k in range(3))
    if reach <= B.CLUSTER_SAFE_M or depth >= 3 or len(tris_rec) < 2:
        return [(tris_rec, origin)]
    ax = max(range(3), key=lambda k: hi[k] - lo[k])
    mid = (lo[ax] + hi[ax]) * 0.5
    halves = [[], []]
    for t in tris_rec:
        c = (t[0][0][ax] + t[1][0][ax] + t[2][0][ax]) / 3.0
        halves[0 if c < mid else 1].append(t)
    out = []
    for h in halves:
        if h:
            hp = [v[0] for t in h for v in t]
            centre = tuple(round((min(q[k] for q in hp) + max(q[k] for q in hp)) * 0.5, 3) for k in range(3))
            out.extend(split_for_clusters(B, h, centre, depth + 1))
    return out
