#!/usr/bin/env python3
"""Compose the 2400x1350 README hero banner (Phase V3, Part B).

The top row uses clean centre crops of finished 3D renders (HUD-free); the
bottom row redraws the two 2D signature panels with larger banner typography.
"""
from __future__ import annotations

import argparse
import os
import sys
import tempfile
from pathlib import Path

os.environ.setdefault("MPLCONFIGDIR", str(Path(tempfile.gettempdir()) / "e8-mpl-cache"))

import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt
from matplotlib.lines import Line2D
from matplotlib.patches import Rectangle
from PIL import Image, ImageColor

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import plot_money_figures as pmf

DEFAULT_CROPS = {
    "fig3d_08_su2_hedgehog_monopole": (220, 225, 2000, 1650),
    "fig3d_12_electroweak_bubble_d6": (240, 225, 1880, 1520),
    "fig3d_02_d6_3d_orbital": (280, 255, 1980, 1185),
    "fig3d_04_self_gravity_boson_star": (215, 300, 2010, 1255),
}

TITLES = {
    "fig3d_08_su2_hedgehog_monopole": "SU(2) hedgehog monopole",
    "fig3d_12_electroweak_bubble_d6": "Constrained 3D electroweak bubble",
    "fig3d_02_d6_3d_orbital": "D6 quasicrystal 3D orbital",
    "fig3d_04_self_gravity_boson_star": "Self-gravitating boson star",
}


def resolve_image(arg, theme):
    p = Path(arg)
    if p.exists():
        return p
    name = arg if arg.lower().endswith(".png") else arg + ".png"
    for base in (pmf.OUT / theme, pmf.OUT):
        cand = base / name
        if cand.exists():
            return cand
    raise SystemExit(f"Image not found: {arg}")


def crop_to_panel(path, target_ratio, panel_px, theme, theme_bg):
    im = Image.open(path).convert("RGB")
    W, H = im.size
    stem = path.stem
    box = DEFAULT_CROPS.get(stem)
    if box is None:
        box = (int(W * 0.11), int(H * 0.12), int(W * 0.88), int(H * 0.80))
    x0, y0, x1, y1 = box
    x0, y0 = max(0, x0), max(0, y0)
    x1, y1 = min(W, x1), min(H, y1)
    im = im.crop((x0, y0, x1, y1))
    w, h = im.size
    ratio = w / h
    bg = ImageColor.getrgb(theme_bg)
    # Letterbox pad with the panel background rather than clipping the subject.
    if ratio > target_ratio:
        newh = int(round(w / target_ratio))
        canvas = Image.new('RGB', (w, newh), bg)
        canvas.paste(im, (0, (newh - h) // 2))
        im = canvas
    elif ratio < target_ratio:
        neww = int(round(h * target_ratio))
        canvas = Image.new('RGB', (neww, h), bg)
        canvas.paste(im, ((neww - w) // 2, 0))
        im = canvas
    return im.resize(panel_px, Image.LANCZOS)


def add_panel_label(fig, x, y, text, th, size=15.0, on_image=False):
    bbox = dict(boxstyle="round,pad=0.16", facecolor=th["bg"], edgecolor="none",
                alpha=0.52 if on_image else 0.0)
    fig.text(x, y, text, fontsize=size, fontweight="bold", color=th["fg"],
             ha="left", va="top", bbox=bbox)


def make_banner(theme, top_left_arg, top_right_arg, out_path=None):
    th = pmf.PALETTES[theme]
    pmf.setup_style()
    # 2400 x 1350 at 200 dpi
    fig = plt.figure(figsize=(12.0, 6.75), dpi=200, facecolor=th["bg"])
    fig_h_px, fig_w_px = 1350, 2400
    # layout
    margin_x, gap_x, margin_top, margin_bottom, gap_y = 0.020, 0.012, 0.025, 0.092, 0.018
    panel_w = (1.0 - 2 * margin_x - gap_x) / 2.0
    panel_h = (1.0 - margin_top - margin_bottom - gap_y) / 2.0
    xs = [margin_x, margin_x + panel_w + gap_x]
    y_top = 1.0 - margin_top - panel_h
    y_bot = margin_bottom
    panel_px = (int(round(panel_w * fig_w_px)), int(round(panel_h * fig_h_px)))
    target_ratio = panel_px[0] / panel_px[1]

    left_path = resolve_image(top_left_arg, theme)
    right_path = resolve_image(top_right_arg, theme)
    left_title = TITLES.get(left_path.stem, left_path.stem.replace("_", " "))
    right_title = TITLES.get(right_path.stem, right_path.stem.replace("_", " "))

    # top row images
    for i, (path, title) in enumerate(((left_path, left_title), (right_path, right_title))):
        img = crop_to_panel(path, target_ratio, panel_px, theme, theme_bg=th['bg'])
        ax = fig.add_axes([xs[i], y_top, panel_w, panel_h])
        ax.imshow(img, interpolation="lanczos", aspect="auto")
        ax.set_axis_off()
        fig.add_artist(Rectangle((xs[i], y_top), panel_w, panel_h,
                                 transform=fig.transFigure, fill=False,
                                 edgecolor=th["spine"], lw=0.7, alpha=0.5))
        add_panel_label(fig, xs[i] + 0.012, y_top + panel_h - 0.018,
                        f"({chr(97+i)})  {title}", th, size=14.4, on_image=True)

    # bottom row: banner-optimised 2D panels
    label_strip = 0.086
    for i, kind in enumerate(("spectral", "thimble")):
        rect = [xs[i] + 0.012, y_bot + 0.008, panel_w - 0.024, panel_h - label_strip]
        ax = fig.add_axes(rect)
        ax.set_facecolor(th["bg"])
        cf = None
        if kind == "spectral":
            pmf.plot_spectral_flow(ax, th, banner=True)
            title = r"Spectral Dimension Flow ($4 \to 6.32 \to 0$)"
        else:
            cf, _ = pmf.plot_thimble_plane(ax, th, banner=True)
            title = "4D Lorentzian Lefschetz Thimble (zero Wick rotation)"
        if cf is not None:
            cax = fig.add_axes([xs[i] + panel_w - 0.040, y_bot + 0.052,
                                0.0065, panel_h - label_strip - 0.090])
            cb = fig.colorbar(cf, cax=cax, ticks=[-12, -6, 0, 6, 12])
            cb.set_label(r"$\mathrm{Re}(iS_0)$", fontsize=6.4, color=th["fg"], labelpad=3)
            cb.ax.tick_params(labelsize=5.5, colors=th["muted"], direction="in",
                              length=2.0, width=0.4)
            cb.outline.set_edgecolor(th["spine"])
            cb.outline.set_linewidth(0.5)
        add_panel_label(fig, xs[i] + 0.012, y_bot + panel_h - 0.018,
                        f"({chr(99+i)})  {title}", th, size=13.0, on_image=False)
        fig.add_artist(Rectangle((xs[i], y_bot), panel_w, panel_h,
                                 transform=fig.transFigure, fill=False,
                                 edgecolor=th["spine"], lw=0.7, alpha=0.5))

    # thin silver dividers
    line_col = "#CDD7E5" if theme == "dark" else "#94A3B8"
    fig.add_artist(Line2D([0.5, 0.5], [margin_bottom, 1.0 - margin_top],
                          transform=fig.transFigure, color=line_col, lw=0.8, alpha=0.35))
    fig.add_artist(Line2D([margin_x, 1.0 - margin_x],
                          [y_top - gap_y / 2.0, y_top - gap_y / 2.0],
                          transform=fig.transFigure, color=line_col, lw=0.8, alpha=0.35))

    footer = ("e8-simulator (sim-v0.9.3) · Zero-Dep Rust + Lean 4 "
              "(11 modules / 45 anchors) · 37 Reproducible Experiments")
    fig.text(0.5, 0.020, footer, color=th["muted"], fontsize=8.6,
             ha="center", va="bottom")

    outdir = pmf.OUT
    outdir.mkdir(parents=True, exist_ok=True)
    if out_path is None:
        out_path = outdir / ("hero_showcase_banner.png" if theme == "dark"
                             else "hero_showcase_banner_light.png")
    out_path = Path(out_path)
    fig.savefig(out_path, dpi=200, facecolor=fig.get_facecolor())
    plt.close(fig)
    return out_path


def main():
    ap = argparse.ArgumentParser(description="Compose the README hero banner")
    ap.add_argument("--theme", default="both", choices=["dark", "light", "both"])
    ap.add_argument("--top-left", default="fig3d_08_su2_hedgehog_monopole")
    ap.add_argument("--top-right", default="fig3d_12_electroweak_bubble_d6")
    args = ap.parse_args()
    themes = ["dark", "light"] if args.theme == "both" else [args.theme]
    for theme in themes:
        out = make_banner(theme, args.top_left, args.top_right)
        im = Image.open(out)
        print(f"[OK] hero banner ({theme}): {out} ({im.size})")


if __name__ == "__main__":
    main()
