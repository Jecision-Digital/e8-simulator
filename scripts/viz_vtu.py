#!/usr/bin/env python3
"""Inspect and 3D-plot e8-simulator .vtu files (VTK XML ASCII UnstructuredGrid).

Stdlib only for parsing/stats; if numpy + matplotlib are importable it renders a 3D
point cloud coloured by --field. Usage:
    python3 scripts/viz_vtu.py results/vtu/m2_hedgehog.vtu
    python3 scripts/viz_vtu.py results/vtu/w8_fopt_bubble_d6.vtu --field wall_energy_density --out /tmp/w8.png
"""
import argparse
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

GEOMETRY_FIELDS = ("window_weight", "star0", "r_par")


def parse_vtu(path):
    root = ET.parse(path).getroot()
    piece = root.find(".//Piece")
    if piece is None:
        raise ValueError(f"{path}: no <Piece> element")
    n_points = int(piece.attrib.get("NumberOfPoints", "0"))
    n_cells = int(piece.attrib.get("NumberOfCells", "0"))
    points = []
    for da in piece.findall(".//Points/DataArray"):
        text = da.text or ""
        values = [float(v) for v in text.split()]
        if len(values) % 3 != 0:
            raise ValueError(f"{path}: point array length not divisible by 3")
        points = [[values[i], values[i + 1], values[i + 2]] for i in range(0, len(values), 3)]
        break
    fields = []
    for da in piece.findall(".//PointData/DataArray"):
        name = da.attrib.get("Name")
        if not name:
            continue
        values = [float(v) for v in (da.text or "").split()]
        fields.append((name, values))
    if len(points) != n_points:
        raise ValueError(f"{path}: expected {n_points} points, parsed {len(points)}")
    for name, values in fields:
        if len(values) != n_points:
            raise ValueError(f"{path}: field {name!r} has {len(values)} values, expected {n_points}")
    return n_points, n_cells, points, fields


def field_stats(values):
    if not values:
        return float("nan"), float("nan"), float("nan")
    lo = min(values)
    hi = max(values)
    mean = sum(values) / len(values)
    return lo, hi, mean


def pick_field(fields, requested):
    names = [name for name, _ in fields]
    if requested:
        if requested not in names:
            raise SystemExit(f"unknown field {requested!r}; available: {', '.join(names)}")
        return requested
    for name in names:
        if name not in GEOMETRY_FIELDS:
            return name
    return names[-1] if names else None


def print_report(path, n_points, n_cells, points, fields, selected):
    print(f"file   : {path}")
    print(f"points : {n_points}")
    print(f"cells  : {n_cells}")
    if points:
        xs = [p[0] for p in points]
        ys = [p[1] for p in points]
        zs = [p[2] for p in points]
        print(f"bbox   : x[{min(xs):.4g}, {max(xs):.4g}] y[{min(ys):.4g}, {max(ys):.4g}] z[{min(zs):.4g}, {max(zs):.4g}]")
    print("fields :")
    for name, values in fields:
        lo, hi, mean = field_stats(values)
        mark = " <-- selected" if name == selected else ""
        print(f"  {name:24s} min={lo:.6g} max={hi:.6g} mean={mean:.6g}{mark}")


def render(path, points, fields, selected, out_path):
    try:
        import numpy as np
        import matplotlib
    except ImportError:
        print("numpy/matplotlib not available: stats only (pip install numpy matplotlib to render a PNG).")
        return 0
    matplotlib.use("Agg")
    import matplotlib.pyplot as plt
    from matplotlib import cm
    from matplotlib.colors import Normalize
    xyz = np.asarray(points, dtype=float)
    vals = np.asarray(dict(fields)[selected], dtype=float)
    fig = plt.figure(figsize=(8, 6))
    ax = fig.add_subplot(111, projection="3d")
    vmin, vmax = float(vals.min()), float(vals.max())
    if vmax <= vmin:
        vmax = vmin + 1.0
    sc = ax.scatter(xyz[:, 0], xyz[:, 1], xyz[:, 2], c=vals, s=6, cmap=cm.viridis, norm=Normalize(vmin, vmax))
    fig.colorbar(sc, ax=ax, shrink=0.7, label=selected)
    ax.set_title(f"{Path(path).name}: {selected}")
    ax.set_xlabel("x")
    ax.set_ylabel("y")
    ax.set_zlabel("z")
    fig.tight_layout()
    fig.savefig(out_path, dpi=140)
    plt.close(fig)
    print(f"wrote  : {out_path}")
    return 0


def main(argv=None):
    parser = argparse.ArgumentParser(description="Inspect and plot e8-simulator .vtu files")
    parser.add_argument("vtu", help="path to a .vtu file (VTK XML ASCII UnstructuredGrid)")
    parser.add_argument("--field", help="PointData field to plot (default: first non-geometry field)")
    parser.add_argument("--out", help="output PNG path (default: <stem>_<field>.png)")
    parser.add_argument("--stats-only", action="store_true", help="print stats only, never render")
    args = parser.parse_args(argv)
    path = Path(args.vtu)
    if not path.is_file():
        print(f"error: file not found: {path}", file=sys.stderr)
        return 2
    try:
        n_points, n_cells, points, fields = parse_vtu(path)
    except (ET.ParseError, ValueError) as exc:
        print(f"error: {exc}", file=sys.stderr)
        return 2
    selected = pick_field(fields, args.field)
    print_report(path, n_points, n_cells, points, fields, selected)
    if args.stats_only or selected is None:
        return 0
    out_path = args.out or str(path.with_name(f"{path.stem}_{selected}.png"))
    return render(path, points, fields, selected, out_path)


if __name__ == "__main__":
    sys.exit(main())
