"""Solid collision for the Reaper props: fits oriented boxes to a part's mesh and gives the drawable
them in place of the donor's 16 collision shapes.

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
The donor's 16 shapes are left where they are, unused: the new lists and boxes go after everything else.
"""
import math
import random
import struct
from collections import deque

BOX = 3
BOX_SIZE = 0x70
# The donor's own flags for its all-purpose shape (weapons, movers, vehicles, cameras)
SOLID_FLAGS = (0x3E, 0x20_07F3_3E40)
MIN_HALF_M = 0.5  # thin plates are thickened (inwards), so fast vehicles can't skip through between frames
MOST_BOXES = 72  # per part
LEAST_GAIN_M4 = 2.0  # a split that frees less than this (m3 of air x m from the part) isn't worth a box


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


def _cut_up(verts, tris, longest):
    """The same surface with no edge longer than `longest`, so one long triangle doesn't need one long box."""
    verts, out, work, mids = list(verts), [], list(tris), {}
    while work:
        t = work.pop()
        i = max(range(3), key=lambda k: math.dist(verts[t[k]], verts[t[(k + 1) % 3]]))
        a, b, c = t[i], t[(i + 1) % 3], t[(i + 2) % 3]
        if math.dist(verts[a], verts[b]) <= longest:
            out.append(t)
            continue
        key = (min(a, b), max(a, b))
        if key not in mids:
            mids[key] = len(verts)
            verts.append(tuple((verts[a][k] + verts[b][k]) / 2 for k in range(3)))
        work += [(a, mids[key], c), (mids[key], b, c)]
    return verts, out


def open_air(verts, tris, cells=44, most=6000):
    """Points `(x, y, z, metres to the surface)` in the air round the part that can be reached from outside
    (not the hollow of a closed shell), at most `most` of them, and the m3 each stands for."""
    lo = [min(p[k] for p in verts) for k in range(3)]
    hi = [max(p[k] for p in verts) for k in range(3)]
    cell = max(hi[k] - lo[k] for k in range(3)) / cells
    o = [lo[k] - 2 * cell for k in range(3)]
    n = [int((hi[k] - lo[k]) / cell) + 5 for k in range(3)]
    row, sheet = n[2], n[1] * n[2]
    wall = bytearray(n[0] * sheet)
    for t in tris:
        a, b, c = (verts[i] for i in t)
        m = int(max(math.dist(a, b), math.dist(a, c), math.dist(b, c)) / (0.7 * cell)) + 1
        for i in range(m + 1):
            for j in range(m + 1 - i):
                p = [a[k] + (b[k] - a[k]) * i / m + (c[k] - a[k]) * j / m for k in range(3)]
                wall[int((p[0] - o[0]) / cell) * sheet + int((p[1] - o[1]) / cell) * row + int((p[2] - o[2]) / cell)] = 1

    def beside(i):
        x, r = divmod(i, sheet)
        y, z = divmod(r, row)
        if x: yield i - sheet
        if x < n[0] - 1: yield i + sheet
        if y: yield i - row
        if y < n[1] - 1: yield i + row
        if z: yield i - 1
        if z < n[2] - 1: yield i + 1

    air = bytearray(len(wall))
    air[0] = 1
    queue = deque([0])
    while queue:
        for j in beside(queue.popleft()):
            if not air[j] and not wall[j]:
                air[j] = 1
                queue.append(j)
    off, seen, out = [0] * len(wall), bytearray(wall), []
    queue = deque(i for i, w in enumerate(wall) if w)
    while queue:
        i = queue.popleft()
        if air[i]:
            x, r = divmod(i, sheet)
            y, z = divmod(r, row)
            out.append((o[0] + (x + 0.5) * cell, o[1] + (y + 0.5) * cell, o[2] + (z + 0.5) * cell, off[i] * cell))
        for j in beside(i):
            if not seen[j] and air[j]:
                seen[j], off[j] = 1, off[i] + 1
                queue.append(j)
    each = cell ** 3
    if len(out) > most:
        random.Random(1).shuffle(out)
        each *= len(out) / most
        out = out[:most]
    return out, each


def _taken(box, air, wider=1.0, by=0.0):
    """The points of `air` inside the box."""
    _, (x, y, z), c, h = box
    cx, cy, cz = _dot(x, c), _dot(y, c), _dot(z, c)
    hx, hy, hz = (v * wider + by for v in h)
    return [p for p in air if abs(p[0] * x[0] + p[1] * x[1] + p[2] * x[2] - cx) <= hx
            and abs(p[0] * y[0] + p[1] * y[1] + p[2] * y[2] - cy) <= hy
            and abs(p[0] * z[0] + p[1] * z[1] + p[2] * z[2] - cz) <= hz]


def _cost(box, air):
    """How much open air the box makes solid, counting more the further it is from the part."""
    return sum(p[3] for p in _taken(box, air))


def _best_split(verts, tris, box, air):
    """The cut across one of the box's axes that frees the most open air."""
    whole = _cost(box, air)
    if whole <= 0 or len(tris) < 2:
        return None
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
            gain = whole - _cost(bl, air) - _cost(br, air)
            if best is None or gain > best[0]:
                best = (gain, (left, bl), (right, br))
    return best


def _thicken_inwards(verts, tris, box):
    """A plate thinner than the least thickness keeps its outer face where the mesh has it."""
    axes, centre, half = box
    pts = _points(verts, tris)
    n = [0.0, 0.0, 0.0]
    area = 0.0
    for t in tris:
        c = _cross(_sub(verts[t[1]], verts[t[0]]), _sub(verts[t[2]], verts[t[0]]))
        n = [n[k] + c[k] for k in range(3)]
        area += math.sqrt(_dot(c, c))
    for k in range(3):
        d = [_dot(axes[k], p) for p in pts]
        spare = half[k] - (max(d) - min(d)) / 2
        out = _dot(axes[k], n) / max(area, 1e-9)
        if spare > 0.01 and abs(out) > 0.5:
            centre = tuple(centre[c] - math.copysign(spare, out) * axes[k][c] for c in range(3))
    return axes, centre, half


def fit_boxes(verts, tris, count=MOST_BOXES):
    """Up to `count` oriented boxes `(axes, centre, half extents)`; every triangle lies inside one. They are
    split where that frees the most open air: the hollow of a closed shell can't be touched, so no box is
    spent on it."""
    size = max(max(p[k] for p in verts) - min(p[k] for p in verts) for k in range(3))
    verts, tris = _cut_up(verts, tris, max(size / 12, 2.0))
    air, each = open_air(verts, tris)
    whole = _best_box(_points(verts, tris))
    work = [(tris, whole, _best_split(verts, tris, whole, air))]
    while len(work) < count:
        i = max((k for k in range(len(work)) if work[k][2]), key=lambda k: work[k][2][0], default=None)
        if i is None or work[i][2][0] * each < LEAST_GAIN_M4:
            break
        _, box, (_, left, right) = work.pop(i)
        near = _taken(box, air, 1.3, 0.5)
        for part, b in (left, right):
            work.append((part, b, _best_split(verts, part, b, near)))
    out = []
    for part, box, _ in work:
        near = _taken(box, air, 1.5, 1.0)
        box = min((box, _best_box(_points(verts, part), thorough=True)), key=lambda b: (_cost(b, near), b[0]))
        axes, centre, half = _thicken_inwards(verts, part, box[1:])
        if _dot(_cross(axes[0], axes[1]), axes[2]) < 0:
            axes = (axes[0], axes[1], tuple(-c for c in axes[2]))
        out.append((axes, centre, half))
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


def _write_tree(sys_, tree, nodes_at, nodes, lo, hi, mid):
    scale = [65534 / (hi[k] - lo[k]) for k in range(3)]
    struct.pack_into("<3f", sys_, tree + 0x00, *lo)
    struct.pack_into("<3f", sys_, tree + 0x10, *hi)
    struct.pack_into("<3f", sys_, tree + 0x20, *mid)
    struct.pack_into("<3f", sys_, tree + 0x30, *scale)
    struct.pack_into("<3f", sys_, tree + 0x40, *(1 / s for s in scale))
    struct.pack_into("<2I", sys_, tree + 0x58, len(nodes), len(nodes))
    for n, (nlo, nhi, value, leaf) in enumerate(nodes):
        a = [max(-32767, math.floor((nlo[k] - mid[k]) * scale[k])) for k in range(3)]
        b = [min(32767, math.ceil((nhi[k] - mid[k]) * scale[k])) for k in range(3)]
        struct.pack_into("<6h2H", sys_, nodes_at + 16 * n, *a, *b, value, leaf)


def write_boxes(sys_, composite, sp, boxes, base):
    """Makes `boxes` the shapes of the composite at system offset `composite`. `sp(offset)` follows a
    pointer (zdr.Resource.sp); `base` is the address system offset 0 loads at. The donor has room for 16
    shapes, so the lists are written anew at the end of `sys_` (a bytearray, which grows). The first 16
    keep the donor's names, so its name table stays right; the rest have none."""
    count = struct.unpack_from("<H", sys_, composite + 0x9A)[0]
    kids, tree = sp(composite + 0x70), sp(composite + 0xA0)
    if sys_[composite + 0x10] != 6 or count != 16 or None in (kids, tree):
        raise ValueError(f"unexpected collision composite (type {sys_[composite + 0x10]}, {count} shapes)")
    boxes = list(boxes)
    while len(boxes) < count:
        boxes.append(boxes[-1])  # every named shape has to be there; repeats are harmless
    old = [sp(kids + 8 * i) for i in range(count)]
    names = [struct.unpack_from("<I", sys_, a + 0x18)[0] for a in old] + [0] * (len(boxes) - count)
    box = next(a for a in old if sys_[a + 0x10] == BOX)
    head, material = bytes(sys_[box : box + 0x10]), struct.unpack_from("<I", sys_, box + 0x4C)[0]
    bounds = []
    for axes, centre, h in boxes:
        r = [sum(abs(axes[j][k]) * h[j] for j in range(3)) for k in range(3)]
        bounds.append(([centre[k] - r[k] for k in range(3)], [centre[k] + r[k] for k in range(3)]))
    nodes = _build_tree(bounds, list(range(len(boxes))))

    def room(size):
        sys_.extend(bytes(-len(sys_) % 16))
        at = len(sys_)
        sys_.extend(bytes(size))
        return at

    n = len(boxes)
    kids, xf, flags, nodes_at, at = room(8 * n), room(64 * n), room(16 * n), room(16 * len(nodes)), room(BOX_SIZE * n)
    for field, where in ((0x70, kids), (0x78, xf), (0x80, xf), (0x88, flags)):
        struct.pack_into("<Q", sys_, composite + field, base + where)
    struct.pack_into("<2H", sys_, composite + 0x98, n, n)
    struct.pack_into("<Q", sys_, tree + 0x50, base + nodes_at)
    for i, (axes, centre, h) in enumerate(boxes):
        a = at + BOX_SIZE * i
        struct.pack_into("<Q", sys_, kids + 8 * i, base + a)
        sys_[a : a + 0x10] = head
        struct.pack_into("<IfI", sys_, a + 0x10, 0x100 | BOX, math.sqrt(_dot(h, h)), names[i])
        struct.pack_into("<4f", sys_, a + 0x20, *h, min(0.04, min(h) / 4))
        struct.pack_into("<3fI", sys_, a + 0x30, *(-c for c in h), 1)
        struct.pack_into("<I", sys_, a + 0x4C, material)
        inertia = [(h[(k + 1) % 3] ** 2 + h[(k + 2) % 3] ** 2) / 3 for k in range(3)]
        struct.pack_into("<4f", sys_, a + 0x60, *inertia, 8 * h[0] * h[1] * h[2])
        for k in range(3):
            struct.pack_into("<4f", sys_, xf + 64 * i + 16 * k, *axes[k], 0.0)
        struct.pack_into("<4f", sys_, xf + 64 * i + 48, *centre, 0.0)
        struct.pack_into("<2Q", sys_, flags + 16 * i, *SOLID_FLAGS)
    lo = [min(b[0][k] for b in bounds) for k in range(3)]
    hi = [max(b[1][k] for b in bounds) for k in range(3)]
    mid = [(lo[k] + hi[k]) / 2 for k in range(3)]
    struct.pack_into("<f", sys_, composite + 0x14, math.dist(lo, hi) / 2)
    struct.pack_into("<3f", sys_, composite + 0x20, *hi)
    struct.pack_into("<3f", sys_, composite + 0x30, *lo)
    struct.pack_into("<3f", sys_, composite + 0x40, *mid)
    struct.pack_into("<3f", sys_, composite + 0x50, *mid)
    _write_tree(sys_, tree, nodes_at, nodes, lo, hi, mid)
    return lo, hi
