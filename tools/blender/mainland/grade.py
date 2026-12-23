"""Limit eight-way travel grades without moving terrace control points."""

from collections import Counter

import numpy as np


def stencils():
    """Differences of barycentric samples a half metre apart on a 1 m lattice.

    Each cell centre takes one quarter from each end of the NW to SE diagonal,
    and one half from its nearest corner. Subtract the weights at its neighbour.
    """
    result = set()
    for sx, sz in ((0, 0), (1, 0), (0, 1), (1, 1)):
        for dx, dz in ((1, 0), (0, 1), (1, 1), (1, -1)):
            weights = Counter()
            for u, v, w in [(sx, sz, -1), (sx + dx, sz + dz, 1)]:
                x, i = divmod(u, 2)
                z, j = divmod(v, 2)
                weights[z, x] += w
                weights[z + 1, x + 1] += w
                weights[z + j, x + i] += 2 * w
            kernel = sorted((z, x, w * 0.25) for (z, x), w in weights.items() if w)
            z0, x0, _ = map(min, zip(*kernel))
            result.add(tuple((z - z0, x - x0, w) for z, x, w in kernel))
    return sorted(result)


def views(heights, free, kernel):
    zmax, xmax, _ = map(max, zip(*kernel))
    for z, x, w in kernel:
        window = np.s_[z:z + heights.shape[0] - zmax, x:x + heights.shape[1] - xmax]
        yield heights[window], free[window] * w, w


def relax(heights, free):
    """Project excessive differences onto the movable vertices of each slope."""
    runs = [list(views(heights, free, kernel)) for kernel in stencils()]
    for _ in range(320):
        worst = 0
        for parts in runs:
            step = sum(h * w for h, _, w in parts)
            sel = np.nonzero(abs(step) > 0.242)
            if not len(sel[0]):
                continue
            worst = max(worst, abs(step[sel]).max())
            norm = sum(a[sel] * w for _, a, w in parts)
            if not norm.all():
                raise ValueError("Incompatible fixed plateaus")
            delta = (step[sel] - np.clip(step[sel], -0.242, 0.242)) / norm
            for view, weight, _ in parts:
                view[sel] -= delta * weight[sel]
        if worst < 0.255:
            return
    raise ValueError(f"Unresolved terrain grade {worst:.4f} m")
