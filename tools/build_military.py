"""The military's own things: the missile, the helicopter's rocket pods and rockets, and the sounds of the aircraft.

The shapes, the pictures and the sound of a launch are worked out below, with fixed seeds, so every PC gets the same. The
missile looks like the one GTA VI's jet fires, whose own model stays black unless the game itself fires it (tried
2026-12-29). The flame and smoke behind a missile are the game's (src/trail.rs).

The jet and the helicopter sound as they do in GTA VI. The game's jets can't be heard when they are flown by a mod, and its
helicopters not beyond some 150 m, so the setup takes their recordings out of the user's own copy of the game (`GAME`) and
this puts them together to be played by the mod. Without them the sounds are worked out here as well.

The props and textures are built by `build_reaper_props.py --class military`. The sounds need nothing but Python:
    python tools/build_military.py --sounds <folder> [--game-sounds <folder with the recordings as .wav>]
"""
import argparse
import array
import math
import pathlib
import random
import wave

MISSILE = "reaper_mil_missile"
PODS = "reaper_mil_pods"
ROCKET = "reaper_mil_rocket"
MODELS = (MISSILE, PODS, ROCKET)
TEXTURES = ("mil_missile_diff", "mil_missile_norm", "mil_pods_diff", "mil_pods_norm")
SOUNDS = ("mil_jet.wav", "mil_heli.wav", "mil_launch.wav")
# Where GTA VI 1.0.2.1 keeps the sounds of the LAZER (`jet_lazer`) and of the Valkyrie (`valkyrie`)
GAME = tuple(
    f"audio.rpf/entries/000072_b01aeadaaeded0b0.rpf/entries/{n}.awc"
    for n in ("000016_41f7a99979b065f9", "000049_00db8a34aea972f8")
)
# What each is put together from: the recording's number in there, and how much of it. In this order:
# `jet_lazer_distant_loop_01`, `jet_lazer_afterburner_loop_01`; `valkyrie_distant_loop_01`, `valkyrie_rear_rotor_loop_01`
LOOPS = {
    "mil_jet.wav": (("02ef037e", 1.0), ("0845bfa3", 0.7)),
    "mil_heli.wav": (("0a06e378", 1.0), ("178fc2fd", 0.45)),
}

# A rocket pod, by the helicopter's own axes: how far out to the side, from where to where along it, and how high its
# middle is, how thick it is, and where the arm begins that holds it, inside the cabin's wall (m; the Valkyrie's cabin
# is some 2.4 m wide, measured in the game). `IN_POD` in src/missile.rs is where a missile leaves it
POD_X_M, POD_Y_M, POD_Z_M, POD_R_M, ARM_X_M = 1.8, (-0.7, 1.45), -0.55, 0.25, 0.95
# The missile and the rocket, tail to nose, and where the missile's lighter bands are, from its tail (m): measured on the
# game's own `w_ammo_jet_rocket_01` and `w_ammo_70mm_rocket_01`
MISSILE_M, ROCKET_M = 2.525, 1.239
BANDS_M = ((0.854, 0.909), (1.401, 1.457), (1.775, 1.796), (1.915, 1.936), (2.458, 2.498))
# From how far round to how far round each of the rocket's folded fins is wrapped, going outwards (degrees)
WRAPPED = ((69, 16), (189, 131), (308, 251))
# Their paint, matched to a film of the game's missile: its model has no colours of its own. The rocket's is assumed to
# be the same
STEEL, BAND, FIN = (58, 55, 51), (100, 94, 88), (44, 42, 40)
# The part of the missile's picture, from the left, that isn't its body
BODY_U = 0.1


# ---- Pictures ------------------------------------------------------------------------------------

def _clouds(size: int, seed: int, first: int = 4, octaves: int = 6):
    """Soft lumps, 0..255, that repeat without a seam."""
    from PIL import Image, ImageChops
    rng = random.Random(seed)
    out = Image.new("L", (size, size), 0)
    n, share = first, 0.5
    for _ in range(octaves):
        small = Image.new("L", (n, n))
        small.putdata([rng.randrange(256) for _ in range(n * n)])
        wide = Image.new("L", (3 * n, 3 * n))
        for i in range(9):
            wide.paste(small, (i % 3 * n, i // 3 * n))
        big = wide.resize((3 * size, 3 * size), Image.BICUBIC).crop((size, size, 2 * size, 2 * size)) if n * 8 <= size else \
            wide.resize((3 * size, 3 * size), Image.BILINEAR).crop((size, size, 2 * size, 2 * size))
        out = ImageChops.add(out, big.point(lambda v, k=share: int(v * k)))
        n, share = n * 2, share * 0.5
    return out


def missile_pictures(size: int, diff_png: pathlib.Path, norm_png: pathlib.Path):
    """Along it from left (tail) to right (nose), round it from top to bottom: the missile in the upper half, the
    rocket below. What is left of `BODY_U` paints its fins and its back."""
    from PIL import Image, ImageDraw
    img, half = Image.new("RGB", (size, size)), size // 2
    worn = _clouds(half, 37).resize((size, half))
    for top, long, bands in ((0, MISSILE_M, BANDS_M), (half, ROCKET_M, ())):
        part = Image.merge("RGB", [worn.point(lambda v, c=c: max(0, min(255, int(c * (0.86 + 0.28 * v / 255))))) for c in STEEL])
        d = ImageDraw.Draw(part)
        d.rectangle([0, 0, BODY_U * size, half], fill=FIN)
        at = lambda y, long=long: (BODY_U + (1.0 - BODY_U) * y / long) * size
        for y in bands:
            d.rectangle([at(y[0]), 0, at(y[1]), half], fill=BAND)
        img.paste(part, (0, top))
    img.save(diff_png)
    Image.new("RGB", (size, size), (128, 128, 255)).save(norm_png)


def pod_pictures(size: int, diff_png: pathlib.Path, norm_png: pathlib.Path):
    """The upper half is the paint, along the pod from left to right and round it from top to bottom; below that its
    front with the 19 tubes, and its back."""
    from PIL import Image, ImageDraw
    paint, half = (88, 92, 94), size // 2
    img = Image.new("RGB", (size, size), paint)
    worn = _clouds(half, 31).resize((size, half)).point(lambda v: int(v * 0.16))
    img.paste(Image.merge("RGB", [worn.point(lambda v, c=c: max(0, c - 14 + v)) for c in paint]), (0, 0))
    d = ImageDraw.Draw(img)
    for x in (0.03, 0.30, 0.62, 0.95):  # Seams, with a row of rivets along each
        d.line([(x * size, 0), (x * size, half)], fill=(46, 48, 50), width=5)
        for i in range(24):
            y = (i + 0.5) * half / 24
            d.ellipse([x * size + 9, y - 3, x * size + 15, y + 3], fill=(58, 60, 62))
    d.rectangle([0.84 * size, 0, 0.875 * size, half], fill=(150, 118, 34))
    r = half / 2
    for cx, tip in ((r, (96, 98, 74)), (3 * r, (30, 29, 28))):
        cy = half + r
        d.ellipse([cx - r, cy - r, cx + r, cy + r], fill=(70, 73, 75))
        for n, far in ((1, 0.0), (6, 0.41), (12, 0.79)):
            for i in range(n):
                a = math.tau * (i + 0.5 * (n == 12)) / n
                x, y = cx + far * r * math.cos(a), cy + far * r * math.sin(a)
                for k, fill in ((0.172, (112, 115, 117)), (0.148, (10, 10, 11)), (0.085, tip)):
                    d.ellipse([x - k * r, y - k * r, x + k * r, y + k * r], fill=fill)
    img.save(diff_png)
    Image.new("RGB", (size, size), (128, 128, 255)).save(norm_png)


# ---- Shapes --------------------------------------------------------------------------------------

def _lathe(mesh, profile, segs, lump=None, mid=(0.0, 0.0), uv=None):
    """Turns `profile`, a list of (y, radius, v), about the Y axis or one beside it through `mid` (x, z), seen from
    outside. `uv` says where on the picture a spot is, from how far round it is (0..1) and its v."""
    base = len(mesh.pos)
    for i, (y, r, v) in enumerate(profile):
        (y0, r0, _), (y1, r1, _) = profile[max(i - 1, 0)], profile[min(i + 1, len(profile) - 1)]
        slope = math.atan2(r0 - r1, y1 - y0) if y1 != y0 else 0.0
        for s in range(segs + 1):
            a = math.tau * s / segs
            k = r * (lump(y, a) if lump else 1.0)
            n = (math.cos(a) * math.cos(slope), math.sin(slope), math.sin(a) * math.cos(slope))
            mesh.vert((mid[0] + k * math.cos(a), y, mid[1] + k * math.sin(a)), n, uv(s / segs, v) if uv else (s / segs, v))
    row = segs + 1
    for i in range(len(profile) - 1):
        for s in range(segs):
            a, b = base + i * row + s, base + (i + 1) * row + s
            mesh.tris.extend([(a, b, b + 1), (a, b + 1, a + 1)])


def _plate(mesh, outline, side, uv, half):
    """A flat fin of this outline, a list of (distance from the middle, y) that every corner of can be seen from the
    first, standing out in the direction `side` (x, z), `half` as thick as that either way, with its rim."""
    c, s = side
    at = lambda r, y, k: (r * c - k * s, y, r * s + k * c)
    for way in (1.0, -1.0):
        n = (-way * s, 0.0, way * c)
        v = [mesh.vert(at(r, y, way * half), n, uv) for r, y in outline]
        for i in range(1, len(v) - 1):
            mesh.tris.append((v[0], v[i + 1], v[i]) if way < 0 else (v[0], v[i], v[i + 1]))
    turning = sum(p[0] * q[1] - q[0] * p[1] for p, q in zip(outline, outline[1:] + outline[:1]))
    for (r0, y0), (r1, y1) in zip(outline, outline[1:] + outline[:1]):
        out = ((y1 - y0), -(r1 - r0)) if turning > 0 else (-(y1 - y0), (r1 - r0))
        size = math.hypot(*out) or 1.0
        n = (out[0] / size * c, out[1] / size, out[0] / size * s)
        v = [mesh.vert(at(r, y, k), n, uv) for r, y, k in ((r0, y0, -half), (r1, y1, -half), (r1, y1, half), (r0, y0, half))]
        for t in ((v[0], v[1], v[2]), (v[0], v[2], v[3])):
            mesh.tris.append(t if _faces(mesh, t, n) else (t[0], t[2], t[1]))


def _faces(mesh, tri, n):
    """Whether that triangle is seen from where `n` points."""
    p, q, r = (mesh.pos[i] for i in tri)
    u, v = [q[k] - p[k] for k in range(3)], [r[k] - p[k] for k in range(3)]
    return (u[1] * v[2] - u[2] * v[1]) * n[0] + (u[2] * v[0] - u[0] * v[2]) * n[1] + (u[0] * v[1] - u[1] * v[0]) * n[2] > 0


def _shaft(mesh, outline, segs, top, nozzle):
    """The body: `outline` is (y, radius) from tail to nose; `top` is where its half of the picture begins. `nozzle`: how
    deep and how wide the hole in its back is."""
    back, front = outline[0][0], outline[-1][0]
    rows = [(y, r, BODY_U + (1.0 - BODY_U) * (y - back) / (front - back)) for y, r in outline]
    _lathe(mesh, rows, segs, uv=lambda round_, v: (min(v, 0.998), top + 0.002 + 0.496 * round_))
    deep, wide = nozzle
    _lathe(mesh, [(back + deep, 0.0, 0.0), (back + 0.001, wide, 0.0), (back, outline[0][1], 0.0)], segs,
           uv=lambda round_, v: (0.02, 0.25 + 0.2 * round_))


def missile_mesh(vmesh):
    """Its nose at +Y, its middle at 0. Every length here was measured on the missile that the game's own jet fires
    (`w_ammo_jet_rocket_01`): 2.525 m long, 13 cm thick and 55 cm from tip to tip, its fins crosswise."""
    m = vmesh.Mesh()
    mid, r = MISSILE_M / 2, 0.065
    y = lambda points: [(a - mid, b) for a, b in points]
    _shaft(m, y([(0.0, r), (0.854, r), (0.909, r), (1.401, r), (1.457, r), (1.936, r), (2.291, r), (2.347, 0.061), (2.408, 0.052),
                 (2.458, 0.043), (2.498, 0.0335), (2.513, 0.028), (2.521, 0.0165), (MISSILE_M, 0.0)]), 20, 0.0, (0.036, 0.053))
    # The ones at the tail end in small wheels that stand out a little
    tail = [(0.06, 0.022), (0.261, 0.022), (0.273, 0.046), (0.273, 0.063), (0.261, 0.096), (0.260, 0.383), (0.254, 0.394), (0.109, 0.530), (0.06, 0.535)]
    front = [(0.06, 2.045), (0.190, 2.045), (0.190, 2.053), (0.147, 2.105), (0.134, 2.130), (0.06, 2.287)]
    for i in range(4):
        a = math.tau * (i + 0.5) / 4
        for shape, half in ((tail, 0.0041), (front, 0.0034)):
            _plate(m, [(b, c - mid) for b, c in shape], (math.cos(a), math.sin(a)), (0.05, 0.12), half)
    return m


def rocket_mesh(vmesh):
    """What comes out of a pod, measured on the game's own (`w_ammo_70mm_rocket_01`): 1.239 m long and 6.8 cm thick, with
    four narrow wings halfway that have swung out backwards, and three fins that are still wrapped round its tail."""
    m = vmesh.Mesh()
    mid, r = ROCKET_M / 2, 0.034
    _shaft(m, [(a - mid, b) for a, b in ((0.0, r), (0.4, r), (0.881, r), (1.163, r), (1.182, 0.032), (1.201, 0.026), (1.220, 0.016),
                                         (1.230, 0.0085), (ROCKET_M, 0.0))], 14, 0.5, (0.019, 0.023))
    for i in range(4):
        a = math.tau * i / 4
        _plate(m, [(b, c - mid) for b, c in ((0.030, 0.850), (0.097, 0.720), (0.110, 0.733), (0.034, 0.881))],
               (math.cos(a), math.sin(a)), (0.05, 0.62), 0.001)
    for from_, to in WRAPPED:
        ring = [(math.radians(from_ + (to - from_) * k / 6), 0.0345 + (0.055 - 0.0345) * k / 6) for k in range(7)]
        for way in (1.0, -1.0):
            v = [[m.vert((q * math.cos(a), x - mid, q * math.sin(a)), (way * math.cos(a), 0.0, way * math.sin(a)), (0.05, 0.62)) for a, q in ring]
                 for x in (0.019, 0.097)]
            for k in range(6):
                for t in ((v[0][k], v[0][k + 1], v[1][k + 1]), (v[0][k], v[1][k + 1], v[1][k])):
                    m.tris.append(t if _faces(m, t, m.nrm[t[0]]) else (t[0], t[2], t[1]))
    return m


def _box(mesh, lo, hi, uv):
    """A box from corner to corner, all of it the same spot of the picture."""
    for axis in range(3):
        for end in (0, 1):
            n = [0.0, 0.0, 0.0]
            n[axis] = 1.0 if end else -1.0
            u, v = (axis + 1) % 3, (axis + 2) % 3
            at = []
            for a, b in ((0, 0), (1, 0), (1, 1), (0, 1)):
                p = [0.0, 0.0, 0.0]
                p[axis] = (lo, hi)[end][axis]
                p[u], p[v] = (lo, hi)[a][u], (lo, hi)[b][v]
                at.append(mesh.vert(tuple(p), tuple(n), uv))
            t = [(at[0], at[1], at[2]), (at[0], at[2], at[3])]
            mesh.tris.extend(t if end else [(p, r, q) for p, q, r in t])


def pods_mesh(vmesh):
    """A pod on an arm at either side of the helicopter, whose middle is the prop's."""
    m = vmesh.Mesh()
    segs, (back, front) = 24, POD_Y_M
    along = lambda round_, v: (v, 0.5 * round_)
    for side in (-1.0, 1.0):
        x = side * POD_X_M
        _lathe(m, [(back, POD_R_M * 0.9, 0.0), (back + 0.06, POD_R_M, 0.03), (front - 0.1, POD_R_M, 0.95), (front, POD_R_M * 0.94, 1.0)],
               segs, mid=(x, POD_Z_M), uv=along)
        # Its ends lie a little inside the rim, which is seen from within there
        for y, inside, way, pic, r in ((front, front - 0.05, 1.0, 0.25, POD_R_M * 0.94), (back, back + 0.04, -1.0, 0.75, POD_R_M * 0.9)):
            ring = [(math.cos(math.tau * i / segs), math.sin(math.tau * i / segs)) for i in range(segs)]
            face = [m.vert((x + r * c, inside, POD_Z_M + r * s), (0.0, way, 0.0), (pic + 0.249 * c, 0.75 + 0.249 * s)) for c, s in ring]
            mid = m.vert((x, inside, POD_Z_M), (0.0, way, 0.0), (pic, 0.75))
            lip = [m.vert((x + r * c, y0, POD_Z_M + r * s), (-c, 0.0, -s), (0.5, 0.2)) for y0 in (inside, y) for c, s in ring]
            for i in range(segs):
                j = (i + 1) % segs
                m.tris.append((mid, face[j], face[i]) if way > 0 else (mid, face[i], face[j]))
                a, b, c, d = lip[i], lip[j], lip[segs + i], lip[segs + j]
                m.tris.extend([(a, c, d), (a, d, b)] if way < 0 else [(a, d, c), (a, b, d)])
        top = POD_Z_M + POD_R_M
        lo, hi = sorted((side * ARM_X_M, side * (POD_X_M + 0.08)))
        paint = (0.45, 0.22)
        for y in (0.0, 0.62):
            _box(m, (lo, y, top + 0.04), (hi, y + 0.14, top + 0.12), paint)
        lo, hi = x - 0.06, x + 0.06
        _box(m, (lo, -0.2, top - 0.03), (hi, 0.95, top + 0.05), paint)
    return m


def build(args, props):
    """`props` is build_reaper_props.py with its VISE modules loaded."""
    out, work = pathlib.Path(args.dgtex_out), pathlib.Path(args.dgtex_out) / "_png_work"
    work.mkdir(parents=True, exist_ok=True)
    missile, missile_norm, pods, pods_norm = (work / f"reaper_{name}.png" for name in TEXTURES)
    missile_pictures(1024, missile, missile_norm)
    pod_pictures(1024, pods, pods_norm)
    tex = props.encode_dgtex([
        ("mil_missile_diff", "reaper_mil_missile_diff", missile, props.TPL_DIFF_1K, False),
        ("mil_missile_norm", "reaper_mil_missile_norm", missile_norm, props.TPL_NORM_1K, True),
        ("mil_pods_diff", "reaper_mil_pods_diff", pods, props.TPL_DIFF_1K, False),
        ("mil_pods_norm", "reaper_mil_pods_norm", pods_norm, props.TPL_NORM_1K, True),
    ], out)
    donor_dr, donor_typ = open(args.donor_dr, "rb").read(), open(args.donor_typ, "rb").read()
    for mesh, name, pic in ((missile_mesh, MISSILE, "mil_missile"), (rocket_mesh, ROCKET, "mil_missile"), (pods_mesh, PODS, "mil_pods")):
        print(props.export_mesh_to_rage(mesh(props.vmesh), name, args.out, donor_dr, donor_typ, tex[pic + "_diff"], tex[pic + "_norm"]))


# ---- Sounds --------------------------------------------------------------------------------------

RATE = 44100


def _low(x, hz):
    """Keeps what is below `hz`."""
    k, y, out = 1.0 - math.exp(-math.tau * hz / RATE), 0.0, []
    for v in x:
        y += k * (v - y)
        out.append(y)
    return out


def _high(x, hz):
    return [v - w for v, w in zip(x, _low(x, hz))]


def _loud(x, to):
    """Brings it to this loudness, peaks rounded off."""
    rms = math.sqrt(sum(v * v for v in x) / len(x)) or 1.0
    return [math.tanh(v * to / rms) for v in x]


def _noise(n, seed):
    rng = random.Random(seed)
    return [rng.uniform(-1.0, 1.0) for _ in range(n)]


def jet_sound(seconds=11.0):
    """A jet at full power, the same throughout: it is moved past the player as it plays."""
    n = int(seconds * RATE)
    # The deep roar, the tearing over it, which comes and goes, and the hiss of the air
    roar = _loud(_low(_low(_noise(n, 1), 130.0), 260.0), 0.5)
    tear = _loud(_high(_low(_noise(n, 2), 1100.0), 260.0), 0.32)
    gusts = _loud(_low(_noise(n, 3), 9.0), 0.5)
    hiss = _loud(_high(_low(_noise(n, 4), 5200.0), 2200.0), 0.09)
    out = []
    for i in range(n):
        t = i / RATE
        whine = 0.02 * math.sin(math.tau * 1850.0 * t + 2.0 * math.sin(math.tau * 0.7 * t))
        ends = min(1.0, t / 0.6, (seconds - t) / 1.6)
        out.append((roar[i] + tear[i] * (1.0 + 0.7 * gusts[i]) + hiss[i] + whine) * max(ends, 0.0))
    return out


def heli_sound(seconds=11.0):
    """A helicopter with two blades, for when the game's own recordings can't be had."""
    n = int(seconds * RATE)
    beat = _loud(_low(_low(_noise(n, 7), 210.0), 320.0), 0.5)
    hiss = _loud(_high(_low(_noise(n, 8), 3800.0), 900.0), 0.1)
    out = []
    for i in range(n):
        t = i / RATE
        blow = math.exp(-((t * 10.8) % 1.0) * 5.0)
        ends = min(1.0, t / 0.6, (seconds - t) / 1.6)
        out.append((beat[i] * (0.25 + 1.6 * blow) + hiss[i] * (0.5 + blow)) * max(ends, 0.0))
    return out


def launch_sound(seconds=3.2):
    """A missile let go: a crack, then a rush that falls away."""
    n = int(seconds * RATE)
    rush = _loud(_high(_low(_noise(n, 5), 2600.0), 320.0), 0.5)
    deep = _loud(_low(_low(_noise(n, 6), 170.0), 240.0), 0.5)
    out = []
    for i in range(n):
        t = i / RATE
        come = min(1.0, t / 0.03)
        out.append(come * (rush[i] * (1.1 * math.exp(-t * 1.9) + 0.4 * math.exp(-t * 14.0)) + deep[i] * 1.1 * math.exp(-t * 1.4)) * min(1.0, (seconds - t) / 0.4))
    return out


def recorded(folder: pathlib.Path, parts, seconds=11.0):
    """The game's short loops laid end to end, each a little over the next, with the ends faded. None if one is missing."""
    n, out = int(seconds * RATE), None
    for number, share in parts:
        found = sorted(folder.rglob(f"*{number}.wav"))
        if not found:
            return None
        with wave.open(str(found[0]), "rb") as w:
            if w.getnchannels() != 1 or w.getsampwidth() != 2:
                return None
            rate, x = w.getframerate(), array.array("h", w.readframes(w.getnframes()))
        # To this file's rate, then round and round
        long = int(len(x) * RATE / rate) - 1
        loop = []
        for i in range(long):
            at = i * rate / RATE
            k = int(at)
            loop.append(x[k] + (x[k + 1] - x[k]) * (at - k))
        over = int(0.04 * RATE)
        loop = _loud(loop, 0.25)
        body = loop[over:]
        for i in range(over):
            a = 0.5 * math.pi * i / over
            body[i - over] = body[i - over] * math.cos(a) + loop[i] * math.sin(a)
        out = out or [0.0] * n
        for i in range(n):
            out[i] += body[i % len(body)] * share
    return [v * max(0.0, min(1.0, i / RATE / 0.6, (seconds - i / RATE) / 1.6)) for i, v in enumerate(out)]


def write_sounds(folder: pathlib.Path, game: pathlib.Path | None = None):
    folder.mkdir(parents=True, exist_ok=True)
    for name, make in zip(SOUNDS, (jet_sound, heli_sound, launch_sound)):
        x = recorded(game, LOOPS[name]) if game and name in LOOPS else None
        if game and name in LOOPS and x is None:
            print(f"  {name}: the game's recordings weren't found, so it is made up instead")
        x = x or make()
        top = max(abs(v) for v in x)
        with wave.open(str(folder / name), "wb") as w:
            w.setnchannels(1)
            w.setsampwidth(2)
            w.setframerate(RATE)
            w.writeframes(array.array("h", (int(v / top * 30000) for v in x)).tobytes())
        print(f"  {name}: {len(x) / RATE:.1f} s -> {folder / name}")


if __name__ == "__main__":
    ap = argparse.ArgumentParser(description="Makes the military's sounds")
    ap.add_argument("--sounds", required=True, help="Folder to write them to")
    ap.add_argument("--game-sounds", help="Folder with the recordings taken from GTA VI (GAME), as .wav")
    a = ap.parse_args()
    write_sounds(pathlib.Path(a.sounds), pathlib.Path(a.game_sounds) if a.game_sounds else None)
