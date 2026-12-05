#!/usr/bin/env python3
"""Rebuild the label boxes in src/ideas.rs after a change of axes.

The boxes were hand-drawn for seven axes, fitted around clusters of reference
figures. Merging axes (liberty+democracy -> autonomy, progressivism+
transhumanism -> progress) cannot be done by averaging thresholds: averaging
pushes those figures out of their own boxes (22 of 65 lost their label).

So the boxes are rebuilt from the data. For every idea, replay the previous
table (--from) against the previous figure vectors, collect the figures the box
used to cover (margin >= 0), project them onto the new axes and replace the box
with their bounding box plus PAD. Ideas that covered no figure keep a
projection of their old thresholds; absolute-value conditions are carried over
as authored; a lower bound above its upper bound collapses to the midpoint.

    python3 scripts/regrid_ideas.py --from HEAD --out /tmp/cand.rs
    python3 scripts/regrid_ideas.py --from HEAD --out src/ideas.rs

Only `Idea { ... }` lines are rewritten; the rest is kept from the current file.
The PAIRS map below describes the seven-to-five merge only. The fifth axis
(exopolitics) replaced revolutionism afterwards and was authored by hand,
so re-running this script against the present axes would be wrong.
"""

import argparse
import re
import subprocess
import sys

# new axis index -> the old axes it is the mean of
PAIRS = {0: [0], 1: [1, 4], 2: [2, 3], 3: [5], 4: [6]}
OLD_AXIS = {old: new for new, olds in PAIRS.items() for old in olds}
NEW_AXES = len(PAIRS)
PAD = 0.05
# a value sitting exactly on a strict bound does not count as inside it
EPS = 1e-9
UP = ("Lt", "Le")

IDEA = re.compile(r'^\s*Idea \{ name: "([^"]+)", family: "[^"]+", conds: &\[(.*?)\] \},')
COND = re.compile(r'\((\d+), (true|false), Cmp::(\w+), (-?[\d.]+)\)')
NUM = re.compile(r'-?\d+\.\d+')
PROFILE = re.compile(r'profile\(\s*"([^"]+)",(.*?)\n\s*\)', re.S)


def git(rev, path):
    return subprocess.run(
        ["git", "show", f"{rev}:{path}"], check=True, capture_output=True, text=True
    ).stdout


def figures(text):
    return {
        name: [float(x) for x in NUM.findall(body)]
        for name, body in PROFILE.findall(text)
    }


def margin(conds, vector):
    """Slack of the tightest condition; >= 0 means the vector is in the box."""
    slack = []
    for axis, absolute, op, threshold in conds:
        value = abs(vector[axis]) if absolute else vector[axis]
        strict = EPS if op in ("Gt", "Lt") else 0.0
        slack.append(threshold - value - strict if op in UP else value - threshold - strict)
    return min(slack)


def remap(conds):
    """Project thresholds onto the merged axes, without looking at any data."""
    bounds = {}
    for axis, absolute, op, threshold in conds:
        bounds.setdefault((OLD_AXIS[axis], absolute, op in UP), []).append(
            (axis, op, threshold)
        )
    out = []
    for (axis, absolute, upper), items in bounds.items():
        per_axis = {}
        for old, op, threshold in items:
            best = per_axis.get(old)
            if best is None or (threshold < best[1] if upper else threshold > best[1]):
                per_axis[old] = (op, threshold)
        ops = [op for op, _ in per_axis.values()]
        mean = sum(t for _, t in per_axis.values()) / len(per_axis)
        op = ("Lt" if "Lt" in ops else "Le") if upper else ("Ge" if "Ge" in ops else "Gt")
        out.append((axis, absolute, op, round(mean, 2)))
    return out


def rebase(conds, points):
    """Bounding box of the figures the old box covered, per new axis."""
    out = [(OLD_AXIS[a], absolute, op, t) for a, absolute, op, t in conds if absolute]
    fixed = {axis for axis, _, _, _ in out}
    if not points:
        return out + [c for c in remap(conds) if c[0] not in fixed]
    for axis in range(NEW_AXES):
        if axis in fixed:
            continue
        column = [point[axis] for point in points]
        out.append((axis, False, "Ge", round(min(column) - PAD, 2)))
        out.append((axis, False, "Lt", round(max(column) + PAD, 2)))
    return out


def repair(conds):
    low = {a: t for a, absolute, op, t in conds if not absolute and op not in UP}
    high = {a: t for a, absolute, op, t in conds if not absolute and op in UP}
    broken = {a for a in low if a in high and low[a] > high[a]}
    if not broken:
        return conds
    out = []
    for axis, absolute, op, threshold in conds:
        if axis in broken:
            mid = (low[axis] + high[axis]) / 2
            threshold = round(mid - PAD if op not in UP else mid + PAD, 2)
        out.append((axis, absolute, op, threshold))
    return out


def clamp(conds):
    """A bound that overflows the cube ends at +-1 and becomes inclusive.

    Strictness exists to keep the vector strictly inside the box; at the edge
    of the cube the only way to cover an edge point is to admit equality.
    """
    out = []
    for axis, absolute, op, threshold in conds:
        if threshold < -1:
            threshold, op = -1.0, "Ge"
        elif threshold > 1:
            threshold, op = 1.0, "Le"
        out.append((axis, absolute, op, round(threshold, 2)))
    return out


def fmt(conds):
    return ", ".join(
        f'({a}, {str(absolute).lower()}, Cmp::{op}, {t:.2f})'
        for a, absolute, op, t in conds
    )


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--from", dest="rev", default="HEAD", help="revision with the previous table and vectors")
    parser.add_argument("--out", default="-", help="target file, - for stdout")
    parser.add_argument("--ideas", default="src/ideas.rs")
    parser.add_argument("--vectors", default="src/vectors.rs")
    args = parser.parse_args()

    old_conds = {}
    for line in git(args.rev, args.ideas).splitlines():
        match = IDEA.match(line)
        if match:
            old_conds[match.group(1)] = [
                (int(a), ab == "true", op, float(t))
                for a, ab, op, t in COND.findall(match.group(2))
            ]
    old_vectors = figures(git(args.rev, args.vectors))
    new_vectors = figures(open(args.vectors, encoding="utf-8").read())

    lines, regridded = [], 0
    with open(args.ideas, encoding="utf-8") as handle:
        current = handle.read().splitlines()
    for line in current:
        match = IDEA.match(line)
        if not match or match.group(1) not in old_conds:
            lines.append(line)
            continue
        conds = old_conds[match.group(1)]
        covered = [
            new_vectors[name]
            for name in old_vectors
            if name in new_vectors and margin(conds, old_vectors[name]) >= 0
        ]
        box = sorted(
            clamp(repair(rebase(conds, covered))), key=lambda c: (c[0], c[1], c[2])
        )
        lines.append(line[: match.start(2)] + fmt(box) + line[match.end(2) :])
        regridded += 1

    text = "\n".join(lines) + "\n"
    if args.out == "-":
        sys.stdout.write(text)
    else:
        with open(args.out, "w", encoding="utf-8") as handle:
            handle.write(text)
    print(f"regridded {regridded} ideas against {len(new_vectors)} figures", file=sys.stderr)


if __name__ == "__main__":
    main()
