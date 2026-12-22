"""Solid collision for the Reaper props: fits oriented boxes to a part's mesh and writes them over
the 16 collision shapes the donor drawable already carries.

GTA VI 1.0.2.1 collision composite (drawable +0xC8), decoded from Prop_Am_Camera_Action_01a.#dr:
  composite  +0x10 type 6, +0x14 radius, +0x20 max, +0x30 min, +0x40 centre of gravity
             +0x70 child pointers, +0x78 (= +0x80) child transforms, +0x88 child flags,
             +0x90 name table (child +0x18 hash -> child index; not a spatial tree),
             +0x98 / +0x9A child capacity and count (u16), +0xA0 lookup tree
  tree       +0x00 min, +0x10 max, +0x20 centre, +0x30 quantise scale (65535 / size), +0x40 its
             inverse, +0x50 node pointer, +0x58 node count (31), +0x5C capacity (33)
  node       16 bytes, depth first: i16 min[3], i16 max[3] (quantised about the centre), then
             (nodes in this subtree, 0) for a branch or (child index, 1) for a leaf.
             Ray tests use the tree, so it must match the shapes
  transform  64 bytes: rows = the shape's X, Y, Z axes, then its position (all w = 0)
  flags      16 bytes: what the shape is (u64), what it collides with (u64)
  box        type 3, 0x70 bytes: +0x14 radius, +0x18 hash, +0x20 half extents (w = margin),
             +0x30 their negative (w = 1), +0x4C material, +0x60 inertia terms (w = volume)
Every child slot of the donor is at least 0x70 bytes, so boxes are written in place. The hashes stay,
so the name table stays valid.
"""
import math
import struct

BOX = 3
BOX_SIZE = 0x70
# The donor's own flags for its all-purpose shape (weapons, movers, vehicles, cameras)
SOLID_FLAGS = (0x3E, 0x20_07F3_3E40)
MIN_HALF_M = 1.0  # thin plates are thickened, so fast vehicles can't skip through between frames


def _sub(a, b):
    return (a[0] - b[0], a[1] - b[1], a[2] - b[2])


def _dot(a, b):
    return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]


def _cross(a, b):
    return (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])


def _norm(a):
    l = math.sqrt(_dot(a, a))
    return (a[0] / l, a[1] / l, a[2] / l) if l > 1e-9 else None


def _principal_axes(pts):
    """Eigenvectors of the points' covariance (Jacobi rotations)."""
    n = len(pts)
    c = [sum(p[k] for p in pts) / n for k in range(3)]
    A = [[sum((p[i] - c[i]) * (p[j] - c[j]) for p in pts) / n for j in range(3)] for i in range(3)]
    V = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]
    for _ in range(24):
        i, j = max(((0, 1), (0, 2), (1, 2)), key=lambda ij: abs(A[ij[0]][ij[1]]))
        if abs(A[i][j]) < 1e-9:
            break
        th = 0.5 * math.atan2(2 * A[i][j], A[i][i] - A[j][j])
        co, si = math.cos(th), math.sin(th)
        for k in range(3):
            A[k][i], A[k][j] = co * A[k][i] + si * A[k][j], -si * A[k][i] + co * A[k][j]
        for k in range(3):
            A[i][k], A[j][k] = co * A[i][k] + si * A[j][k], -si * A[i][k] + co * A[j][k]
        for k in range(3):
            V[k][i], V[k][j] = co * V[k][i] + si * V[k][j], -si * V[k][i] + co * V[k][j]
    x = _norm(tuple(V[k][0] for k in range(3)))
    y = _norm(tuple(V[k][1] for k in range(3)))
    return x, y, _norm(_cross(x, y))


def _box_on(axes, pts):
    """(volume, axes, centre, half extents) of the points' box along `axes`."""
    lo, hi = [], []
    for a in axes:
        d = [a[0] * p[0] + a[1] * p[1] + a[2] * p[2] for p in pts]
        lo.append(min(d))
        hi.append(max(d))
    half = [max((hi[k] - lo[k]) / 2, MIN_HALF_M) for k in range(3)]
    mid = [(hi[k] + lo[k]) / 2 for k in range(3)]
    centre = tuple(sum(axes[k][c] * mid[k] for k in range(3)) for c in range(3))
    return 8 * half[0] * half[1] * half[2], axes, centre, half


WORLD = ((1.0, 0.0, 0.0), (0.0, 1.0, 0.0), (0.0, 0.0, 1.0))


def _best_box(pts, thorough=False):
    pa = _principal_axes(pts)
    best = min((_box_on(WORLD, pts), _box_on(pa, pts)), key=lambda b: b[0])
    if thorough:
        for base in (best[1], pa):
            for k in range(3):
                x, y, z = base[k], base[(k + 1) % 3], base[(k + 2) % 3]
                for step in range(1, 12):
                    t = math.pi / 2 * step / 12
                    c, s = math.cos(t), math.sin(t)
                    y2 = tuple(c * y[i] + s * z[i] for i in range(3))
                    b = _box_on((x, y2, _cross(x, y2)), pts)
                    if b[0] < best[0]:
                        best = b
    return best


def _points(verts, tris):
    return [verts[i] for i in {i for t in tris for i in t}]


def _best_split(verts, tris, box):
    """The cut across one of the box's axes that leaves the least total volume."""
    best = None
    for a in box[1]:
        key = sorted((sum(_dot(a, verts[i]) for i in t), n) for n, t in enumerate(tris))
        for q in (0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9):
            cut = int(len(key) * q)
            if cut < 1 or cut >= len(key):
                continue
            left = [tris[n] for _, n in key[:cut]]
            right = [tris[n] for _, n in key[cut:]]
            bl, br = _best_box(_points(verts, left)), _best_box(_points(verts, right))
            gain = box[0] - bl[0] - br[0]
            if best is None or gain > best[0]:
                best = (gain, (left, bl), (right, br))
    return best


def fit_boxes(verts, tris, count=16):
    """`count` oriented boxes `(axes, centre, half extents)`; every triangle lies inside one."""
    whole = _best_box(_points(verts, tris))
    work = [(tris, whole, _best_split(verts, tris, whole))]
    while len(work) < count:
        i = max((k for k in range(len(work)) if work[k][2]), key=lambda k: work[k][2][0], default=None)
        if i is None:
            break
        _, _, (_, left, right) = work.pop(i)
        for part, box in (left, right):
            work.append((part, box, _best_split(verts, part, box) if len(part) > 1 else None))
    out = []
    for part, _, _ in work:
        _, axes, centre, half = _best_box(_points(verts, part), thorough=True)
        if _dot(_cross(axes[0], axes[1]), axes[2]) < 0:
            axes = (axes[0], axes[1], tuple(-c for c in axes[2]))
        out.append((axes, centre, half))
    while len(out) < count:
        out.append(out[-1])  # the donor has 16 slots; repeats are harmless
    return out


def _build_tree(bounds, items):
    """Depth-first nodes `(lo, hi, value, is_leaf)` over the shapes' bounds."""
    lo = [min(bounds[i][0][k] for i in items) for k in range(3)]
    hi = [max(bounds[i][1][k] for i in items) for k in range(3)]
    if len(items) == 1:
        return [(lo, hi, items[0], 1)]
    mids = [[bounds[i][0][k] + bounds[i][1][k] for i in items] for k in range(3)]
    ax = max(range(3), key=lambda k: max(mids[k]) - min(mids[k]))
    order = sorted(items, key=lambda i: bounds[i][0][ax] + bounds[i][1][ax])
    half = len(order) // 2
    kids = _build_tree(bounds, order[:half]) + _build_tree(bounds, order[half:])
    return [(lo, hi, len(kids) + 1, 0)] + kids


def _write_tree(sys_, tree, nodes_at, bounds, lo, hi, mid):
    nodes = _build_tree(bounds, list(range(len(bounds))))
    if struct.unpack_from("<I", sys_, tree + 0x58)[0] != len(nodes):
        raise ValueError("unexpected collision tree size")
    scale = [65534 / (hi[k] - lo[k]) for k in range(3)]
    struct.pack_into("<3f", sys_, tree + 0x00, *lo)
    struct.pack_into("<3f", sys_, tree + 0x10, *hi)
    struct.pack_into("<3f", sys_, tree + 0x20, *mid)
    struct.pack_into("<3f", sys_, tree + 0x30, *scale)
    struct.pack_into("<3f", sys_, tree + 0x40, *(1 / s for s in scale))
    for n, (nlo, nhi, value, leaf) in enumerate(nodes):
        a = [max(-32767, math.floor((nlo[k] - mid[k]) * scale[k])) for k in range(3)]
        b = [min(32767, math.ceil((nhi[k] - mid[k]) * scale[k])) for k in range(3)]
        struct.pack_into("<6h2H", sys_, nodes_at + 16 * n, *a, *b, value, leaf)


def write_boxes(sys_, composite, sp, boxes):
    """Writes `boxes` over the composite at system offset `composite`. `sp(offset)` follows a
    pointer (zdr.Resource.sp)."""
    count = struct.unpack_from("<H", sys_, composite + 0x9A)[0]
    kids, xf, flags = sp(composite + 0x70), sp(composite + 0x78), sp(composite + 0x88)
    if sys_[composite + 0x10] != 6 or count != len(boxes) or None in (kids, xf, flags):
        raise ValueError(f"unexpected collision composite (type {sys_[composite + 0x10]}, {count} shapes)")
    at = [sp(kids + 8 * i) for i in range(count)]
    order = sorted(at)
    if any(b - a < BOX_SIZE for a, b in zip(order, order[1:])):
        raise ValueError("a collision shape is smaller than a box")
    material = next(struct.unpack_from("<I", sys_, a + 0x4C)[0] for a in at if sys_[a + 0x10] == BOX)
    lo, hi = [1e9] * 3, [-1e9] * 3
    bounds = []
    for i, (axes, centre, h) in enumerate(boxes):
        a = at[i]
        name = struct.unpack_from("<I", sys_, a + 0x18)[0]
        sys_[a + 0x10 : a + BOX_SIZE] = bytes(BOX_SIZE - 0x10)
        struct.pack_into("<IfI", sys_, a + 0x10, 0x100 | BOX, math.sqrt(_dot(h, h)), name)
        struct.pack_into("<4f", sys_, a + 0x20, *h, min(0.04, min(h) / 4))
        struct.pack_into("<3fI", sys_, a + 0x30, *(-c for c in h), 1)
        struct.pack_into("<I", sys_, a + 0x4C, material)
        inertia = [(h[(k + 1) % 3] ** 2 + h[(k + 2) % 3] ** 2) / 3 for k in range(3)]
        struct.pack_into("<4f", sys_, a + 0x60, *inertia, 8 * h[0] * h[1] * h[2])
        for k in range(3):
            struct.pack_into("<4f", sys_, xf + 64 * i + 16 * k, *axes[k], 0.0)
        struct.pack_into("<4f", sys_, xf + 64 * i + 48, *centre, 0.0)
        struct.pack_into("<2Q", sys_, flags + 16 * i, *SOLID_FLAGS)
        r = [sum(abs(axes[j][k]) * h[j] for j in range(3)) for k in range(3)]
        bounds.append(([centre[k] - r[k] for k in range(3)], [centre[k] + r[k] for k in range(3)]))
        lo = [min(lo[k], bounds[-1][0][k]) for k in range(3)]
        hi = [max(hi[k], bounds[-1][1][k]) for k in range(3)]
    mid = [(lo[k] + hi[k]) / 2 for k in range(3)]
    struct.pack_into("<f", sys_, composite + 0x14, math.dist(lo, hi) / 2)
    struct.pack_into("<3f", sys_, composite + 0x20, *hi)
    struct.pack_into("<3f", sys_, composite + 0x30, *lo)
    struct.pack_into("<3f", sys_, composite + 0x40, *mid)
    struct.pack_into("<3f", sys_, composite + 0x50, *mid)
    tree = sp(composite + 0xA0)
    nodes_at = sp(tree + 0x50) if tree is not None else None
    if nodes_at is None:
        raise ValueError("the collision composite has no lookup tree")
    _write_tree(sys_, tree, nodes_at, bounds, lo, hi, mid)
    return lo, hi
