"""Renders the built Destroyer parts posed by the baked animation bank, the way the plugin places
them (part vertex v on pose slot i goes to pose[i].pos + rotate(pose[i].quat, v)).

    python tools/preview_destroyer.py <des_preview.pkl> <reaper_des_anims.bin> <out.png> [view ...]

A view is `kind:frame:yaw:pitch[:half_m]`, with kind idle | walk | fire | landing | open (the
open-plates clip, frame 0-10) | firing (CB_Fire frame with the plates fully open, the way the plugin
shows it while the beam fires); yaw 0 looks at the Destroyer's front. With `half_m` the view is a
close-up of the head, that many metres either side of the muzzle. Each slot is tinted lightly so the split is visible; the projector is red and
the muzzle (from parts_des.rs) is a yellow ring.
"""
import math
import os
import pickle
import re
import struct
import sys

from PIL import Image, ImageDraw

SRC = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "src")
# umodel's output folder: setup_reaper.py's, or the one in REAPER_UMODEL_OUT
UMODEL_OUT = os.environ.get("REAPER_UMODEL_OUT") or os.path.join(SRC, "..", ".work", "umodel_out")
TEX_DIR = os.path.join(UMODEL_OUT, "BioD_Gth002_999Reaper", "Texture2D")
TINT = [(1.0, 1.0, 1.0), (1.0, 1.0, 1.0)] + [(1.15, 0.95, 0.95), (0.95, 1.15, 0.95), (0.95, 0.95, 1.2)] * 4 + [(1.0, 1.0, 1.0)] * 68


def load_bank(path):
    b = open(path, "rb").read()
    magic, n, fps, idle_n, walk_n, stomp_n, fire_n = struct.unpack_from("<4sIfIIII", b, 0)
    assert magic in (b"RVI3", b"RVI4", b"RVI5", b"RVI6")
    o = 28 + 4 + 5 * 24
    open_n, kids, plates = 0, [], []
    if magic in (b"RVI4", b"RVI5", b"RVI6"):
        open_n, nk = struct.unpack_from("<II", b, o)
        kids = list(struct.unpack_from(f"<{nk}I", b, o + 8))
        o += 8 + 4 * nk
        (np_,) = struct.unpack_from("<I", b, o)
        plates = list(struct.unpack_from(f"<{np_}I", b, o + 4))
        o += 4 + 4 * np_
    unfold_n = 0
    if magic in (b"RVI5", b"RVI6"):
        (unfold_n,) = struct.unpack_from("<I", b, o)
        o += 4
    if magic == b"RVI6":
        (n_foot,) = struct.unpack_from("<I", b, o)
        o += 4 + 5 * (4 * n_foot + 32)

    def pose():
        nonlocal o
        out = []
        for _ in range(n):
            out.append((struct.unpack_from("<3f", b, o), struct.unpack_from("<4f", b, o + 12)))
            o += 28
        return out
    landing = pose()
    idle = [pose() for _ in range(idle_n)]
    walk = []
    for _ in range(walk_n):
        o += 4
        walk.append(pose())
    o += stomp_n * 20
    fire = [pose() for _ in range(fire_n)]
    opn = [pose() for _ in range(open_n)]
    unfold = [pose() for _ in range(unfold_n)]
    firing = []
    for f in fire:
        # the plugin's graft at full weight: plates take the open clip's last frame, relative to the head
        g = list(f)
        if opn:
            for k in plates:
                g[k] = compose(f[1], rel(opn[-1][1], opn[-1][k]))
        firing.append(g)
    return {"landing": [landing], "idle": idle, "walk": walk, "fire": fire, "open": opn, "firing": firing, "unfold": unfold}


def qmul(a, b):
    ax, ay, az, aw = a
    bx, by, bz, bw = b
    return (aw * bx + ax * bw + ay * bz - az * by, aw * by - ax * bz + ay * bw + az * bx,
            aw * bz + ax * by - ay * bx + az * bw, aw * bw - ax * bx - ay * by - az * bz)


def rel(parent, child):
    inv = (-parent[1][0], -parent[1][1], -parent[1][2], parent[1][3])
    d = tuple(child[0][k] - parent[0][k] for k in range(3))
    return (qrot(inv, d), qmul(inv, child[1]))


def compose(parent, r):
    o = qrot(parent[1], r[0])
    return (tuple(parent[0][k] + o[k] for k in range(3)), qmul(parent[1], r[1]))


def qrot(q, v):
    qx, qy, qz, qw = q
    tx = 2 * (qy * v[2] - qz * v[1])
    ty = 2 * (qz * v[0] - qx * v[2])
    tz = 2 * (qx * v[1] - qy * v[0])
    return (v[0] + qw * tx + (qy * tz - qz * ty), v[1] + qw * ty + (qz * tx - qx * tz), v[2] + qw * tz + (qx * ty - qy * tx))


TEX = {}


def tex(g):
    if g not in TEX:
        TEX[g] = Image.open(os.path.join(TEX_DIR, f"RPR_BOS_{g.capitalize()}_Diff.png")).convert("RGB").resize((1024, 1024))
    return TEX[g]


def muzzle_from_parts():
    s = open(os.path.join(SRC, "parts_des.rs"), encoding="utf-8").read()
    m = re.search(r"GunMount \{ part: None, pose_idx: (\d+), .*?muzzle: \[([-\d.]+), ([-\d.]+), ([-\d.]+)\]", s)
    return (int(m.group(1)), tuple(float(m.group(k)) for k in (2, 3, 4))) if m else None


def render(groups, pose, yaw, pitch, W, H, title, muzzle=None, half=None):
    cy, sy = math.cos(math.radians(yaw)), math.sin(math.radians(yaw))
    cp, sp = math.cos(math.radians(pitch)), math.sin(math.radians(pitch))

    def cam(p):
        # RAGE: +Y forward, +X right. Camera in front looking back (yaw 0), turned by yaw.
        x, y, z = p
        X = x * cy - y * sy
        Y = x * sy + y * cy
        return (-X, z * cp - Y * sp, Y * cp + z * sp)   # depth: larger = nearer the camera

    tris = []
    for (si, g), recs in groups.items():
        pos, q = pose[si]
        for t in recs:
            w = [tuple(pos[k] + r[k] for k in range(3)) for r in (qrot(q, v[0]) for v in t)]
            tris.append(([cam(p) for p in w], [v[1] for v in t], g, si))
    if half and muzzle:
        si, m = muzzle
        r = qrot(pose[si][1], m)
        mc = cam(tuple(pose[si][0][k] + r[k] for k in range(3)))
        cx, cyy = mc[0], mc[1] + half * 0.15
        s = W / (2 * half)
        tris = [t for t in tris if any(abs(p[0] - cx) < half * 1.3 and abs(p[1] - cyy) < half * 1.3 for p in t[0])]
    else:
        xs = [p[0] for t in tris for p in t[0]]
        ys = [p[1] for t in tris for p in t[0]]
        x0, y0, x1, y1 = min(xs), min(ys + [0.0]), max(xs), max(ys)
        s = min(W / (x1 - x0), H / (y1 - y0)) * 0.92
        cx, cyy = (x0 + x1) / 2, (y0 + y1) / 2
    P = lambda p: (W / 2 + (p[0] - cx) * s, H / 2 - (p[1] - cyy) * s)
    im = Image.new("RGB", (W, H), (176, 186, 198))
    d = ImageDraw.Draw(im)
    gy = P((0, 0, 0))[1]
    if gy < H:
        d.rectangle((0, max(0, gy), W, H), fill=(120, 126, 112))
    out = []
    for (A, B, C), uv, g, si in tris:
        u = [B[k] - A[k] for k in range(3)]
        v = [C[k] - A[k] for k in range(3)]
        n = (u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0])
        ln = math.sqrt(sum(k * k for k in n)) or 1.0
        L = abs(n[0] * 0.35 + n[1] * 0.72 + n[2] * 0.6) / ln
        if g == "emis":
            col = (255, 40, 30)
        else:
            uu = sum(q[0] for q in uv) / 3 % 1
            vv = sum(q[1] for q in uv) / 3 % 1
            r, gg, bb = tex(g).getpixel((int(uu * 1023), int(vv * 1023)))
            k = (0.35 + 1.4 * L) * 1.55
            tn = TINT[si]
            col = tuple(min(255, int(c * k * tt)) for c, tt in zip((r, gg, bb), tn))
        out.append(((A[2] + B[2] + C[2]) / 3, [P(A), P(B), P(C)], col))
    out.sort(key=lambda z: z[0])
    for _, p, c in out:
        d.polygon(p, fill=c)
    if muzzle:
        si, m = muzzle
        pos, q = pose[si]
        r = qrot(q, m)
        x, y = P(cam(tuple(pos[k] + r[k] for k in range(3))))
        rr = max(6, W // 90)
        d.ellipse((x - rr, y - rr, x + rr, y + rr), outline=(255, 230, 0), width=3)
    d.text((10, 8), title, fill=(0, 0, 0))
    return im


def main():
    pkl, bank_path, out = sys.argv[1:4]
    views = sys.argv[4:] or ["idle:0:0:8", "idle:0:90:8", "idle:0:35:22", "walk:25:60:12"]
    data = pickle.load(open(pkl, "rb"))
    bank = load_bank(bank_path)
    muzzle = muzzle_from_parts()
    W, H = 1000, 1000
    cols = min(len(views), 2)
    rows = (len(views) + cols - 1) // cols
    sheet = Image.new("RGB", (W * cols, H * rows), (0, 0, 0))
    for i, v in enumerate(views):
        kind, fr, yaw, pitch, *rest = v.split(":")
        half = float(rest[0]) if rest else None
        frames = bank[kind]
        pose = frames[int(fr) % len(frames)]
        im = render(data["groups"], pose, float(yaw), float(pitch), W, H, f"{kind} f{fr} yaw {yaw} pitch {pitch}", muzzle, half)
        sheet.paste(im, ((i % cols) * W, (i // cols) * H))
    sheet.save(out)
    print(out)


if __name__ == "__main__":
    main()
