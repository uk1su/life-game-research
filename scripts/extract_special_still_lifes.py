"""
Extract and verify:
1. The minimal N=9 multi-step self-repairing strict still life & its exact healing trajectory.
2. The minimal N=10 1-step insertion self-repairing strict still life(s) & explicit Theorem 3 check.
"""
import json
from collections import defaultdict, deque

NEIGHBORS = [(-1,-1),(-1,0),(-1,1),(0,-1),(0,1),(1,-1),(1,0),(1,1)]

def step_b3s23(cells):
    counts = defaultdict(int)
    for r, c in cells:
        for dr, dc in NEIGHBORS:
            counts[(r + dr, c + dc)] += 1
    nxt = set()
    for p, cnt in counts.items():
        if p in cells:
            if cnt in (2, 3):
                nxt.add(p)
        elif cnt == 3:
            nxt.add(p)
    return frozenset(nxt)

def norm_cells(cells):
    if not cells:
        return frozenset()
    mr = min(r for r, _ in cells)
    mc = min(c for _, c in cells)
    return frozenset((r - mr, c - mc) for r, c in cells)

def d4_canonical(cells):
    best = None
    for flip in (False, True):
        for rot in range(4):
            tr = []
            for r, c in cells:
                if flip:
                    c = -c
                for _ in range(rot):
                    r, c = c, -r
                tr.append((r, c))
            mr = min(r for r, _ in tr)
            mc = min(c for _, c in tr)
            key = tuple(sorted((r - mr, c - mc) for r, c in tr))
            if best is None or key < best:
                best = key
    return best

def to_ascii(cells):
    if not cells:
        return ""
    mr = min(r for r, _ in cells)
    mc = min(c for _, c in cells)
    MR = max(r for r, _ in cells)
    MC = max(c for _, c in cells)
    return "\n".join(
        "".join("O" if (r, c) in cells else "." for c in range(mc, MC + 1))
        for r in range(mr, MR + 1)
    )

# 1. N=9 multi-step example from pillar1_results.json
p1_path = r"C:\Users\koto\.gemini\antigravity\brain\96a775cb-0474-4bed-aa22-39dd2223eec6\scratch\monograph\pillar1_results.json"
p1 = json.load(open(p1_path))
print("Multi-step examples in Pillar 1:", p1["multi_step_examples"])

n9_examples = []
for ex in p1["multi_step_examples"]:
    if ex["n"] == 9:
        lines = ex["ascii"].split("\n")
        cells = frozenset(
            (r, c) for r, row in enumerate(lines) for c, ch in enumerate(row) if ch == "O"
        )
        flp = ex["flip"]  # e.g. "del(1,2)" or "ins(1,2)"
        op = flp[:3]
        rc = tuple(int(x) for x in flp[4:-1].split(","))
        pert = (cells - {rc}) if op == "del" else (cells | {rc})
        orig_canon = d4_canonical(cells)
        traj = []
        cur = pert
        for t in range(ex["tau"] + 2):
            traj.append({"t": t, "pop": len(cur), "cells": sorted(list(cur)), "ascii": to_ascii(cur)})
            if d4_canonical(cur) == orig_canon:
                break
            cur = step_b3s23(cur)
        n9_examples.append({
            "n": 9,
            "ascii": ex["ascii"],
            "cells": sorted(list(cells)),
            "flip": flp,
            "tau_heal": ex["tau"],
            "trajectory": traj,
        })
        print(f"\nN=9 Multi-step repair ({flp}, tau={ex['tau']}):")
        for frame in traj:
            print(f"  t={frame['t']} (pop={frame['pop']}):")
            for line in frame["ascii"].split("\n"):
                print("    " + line)

# 2. Find minimal N=10 1-step insertion self-repair still life(s)
# Enumerate N=10 strict still lifes in Python quickly via box search
def is_still_life(cells):
    counts = defaultdict(int)
    for r, c in cells:
        for dr, dc in NEIGHBORS:
            counts[(r + dr, c + dc)] += 1
    for p in cells:
        if counts.get(p, 0) not in (2, 3):
            return False
    for p, cnt in counts.items():
        if cnt == 3 and p not in cells:
            return False
    return True

def is_d2_connected(cells):
    start = next(iter(cells))
    vis = {start}
    q = deque([start])
    while q:
        r, c = q.popleft()
        for dr in range(-2, 3):
            for dc in range(-2, 3):
                nb = (r + dr, c + dc)
                if nb in cells and nb not in vis:
                    vis.add(nb)
                    q.append(nb)
    return len(vis) == len(cells)

def is_strict_sl(cells):
    if not is_d2_connected(cells):
        return False
    vis = set()
    comps = []
    for start in cells:
        if start in vis:
            continue
        vis.add(start)
        q = deque([start])
        comp = {start}
        while q:
            r, c = q.popleft()
            for dr, dc in NEIGHBORS:
                nb = (r + dr, c + dc)
                if nb in cells and nb not in vis:
                    vis.add(nb)
                    comp.add(nb)
                    q.append(nb)
        comps.append(comp)
    m = len(comps)
    if m <= 1:
        return True
    for mask in range(1, (1 << m) - 1):
        s1 = frozenset().union(*(comps[i] for i in range(m) if (mask >> i) & 1))
        s2 = cells - s1
        if len(s1) >= 4 and len(s2) >= 4 and is_still_life(s1) and is_still_life(s2):
            return False
    return True

def enum_n10():
    found = {}
    for h in range(3, 9):
        for w in range(h, 9):
            if h + w > 14:
                continue
            fh, fw = h + 2, w + 2
            g = [[0] * fw for _ in range(fh)]
            def chk(r, c):
                nb = 0
                for dr in (-1, 0, 1):
                    for dc in (-1, 0, 1):
                        if dr == 0 and dc == 0:
                            continue
                        nr, nc = r + dr, c + dc
                        if 0 <= nr < fh and 0 <= nc < fw:
                            nb += g[nr][nc]
                return (nb in (2, 3)) if g[r][c] == 1 else (nb != 3)

            def dfs(r, c, pop):
                if r > h:
                    if pop != 10:
                        return
                    for rr in (h, h + 1):
                        for cc in range(fw):
                            if not chk(rr, cc):
                                return
                    if not (any(g[1][cc] for cc in range(1, w+1)) and
                            any(g[h][cc] for cc in range(1, w+1)) and
                            any(g[rr][1] for rr in range(1, h+1)) and
                            any(g[rr][w] for rr in range(1, h+1))):
                        return
                    cells = frozenset((rr - 1, cc - 1) for rr in range(1, h+1) for cc in range(1, w+1) if g[rr][cc])
                    if is_strict_sl(cells):
                        found[d4_canonical(cells)] = cells
                    return
                nr, nc = (r, c + 1) if c < w else (r + 1, 1)
                for val in (0, 1):
                    if val == 1 and pop >= 10:
                        continue
                    g[r][c] = val
                    ok = chk(r - 1, c - 1)
                    if ok and c == w:
                        ok = chk(r - 1, w) and chk(r - 1, w + 1)
                    if ok and r == 1 and c == w:
                        if not any(g[1][cc] for cc in range(1, w + 1)):
                            ok = False
                    if ok:
                        dfs(nr, nc, pop + val)
                    g[r][c] = 0
            dfs(1, 1, 0)
    return list(found.values())

n10_list = enum_n10()
print(f"\nEnumerated N=10 strict still lifes in Python: {len(n10_list)} (expected 25)")

def verify_thm3(cells, y):
    def nb(p):
        return sum(1 for dr, dc in NEIGHBORS if (p[0]+dr, p[1]+dc) in cells)
    c1 = nb(y) in (1, 4, 5, 6, 7, 8)
    c2 = all(nb((y[0]+dr, y[1]+dc)) == 2 for dr, dc in NEIGHBORS if (y[0]+dr, y[1]+dc) in cells)
    c3 = all(nb((y[0]+dr, y[1]+dc)) not in (2, 3) for dr, dc in NEIGHBORS if (y[0]+dr, y[1]+dc) not in cells)
    return c1 and c2 and c3, nb(y)

n10_ins_examples = []
for cells in n10_list:
    # Check d_inf == 1 dead cells
    cand = set()
    for r, c in cells:
        for dr, dc in NEIGHBORS:
            if (r + dr, c + dc) not in cells:
                cand.add((r + dr, c + dc))
    ins_sites = []
    for y in sorted(cand):
        pert = cells | {y}
        if step_b3s23(pert) == cells:
            ok_thm3, nby = verify_thm3(cells, y)
            ins_sites.append({"y": list(y), "n_A_y": nby, "thm3_verified": ok_thm3})
    if ins_sites:
        n10_ins_examples.append({
            "n": 10,
            "ascii": to_ascii(cells),
            "cells": sorted(list(cells)),
            "insertion_sites": ins_sites,
        })
        print(f"\nN=10 1-step insertion repair still life (sites={ins_sites}):")
        print(to_ascii(cells))

out_path = r"C:\Users\koto\.gemini\antigravity\brain\96a775cb-0474-4bed-aa22-39dd2223eec6\scratch\monograph\special_still_lifes.json"
with open(out_path, "w") as f:
    json.dump({"n9_multistep": n9_examples, "n10_insertion_repair": n10_ins_examples}, f, indent=2)
print(f"\nSaved special_still_lifes.json to {out_path}")
