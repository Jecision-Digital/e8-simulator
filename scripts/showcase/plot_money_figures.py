#!/usr/bin/env python3
"""Publication-grade 2D vector figures for the e8-simulator showcase (Phase V3).

All numerical values are parsed directly from results/*/tables.txt; only the
analytic Halliwell action S0(N) and the 110 GeV hyperbola reference are
constructed from their governing equations, as specified by Phase V3.
"""
from __future__ import annotations

import argparse
import cmath
import math
import os
import re
import tempfile
from pathlib import Path

import numpy as np
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt
from matplotlib.colors import LinearSegmentedColormap, TwoSlopeNorm
from matplotlib.lines import Line2D
from matplotlib.patches import Patch, Rectangle
from matplotlib.ticker import FixedLocator, FuncFormatter, LogLocator, NullFormatter
from PIL import Image

os.environ.setdefault('MPLCONFIGDIR', str(Path(tempfile.gettempdir()) / 'e8-mpl-cache'))
ROOT = Path(__file__).resolve().parents[2]
RESULTS = ROOT / "results"
OUT = ROOT / "docs/assets/showcase"
BOOK_PLATE = False

# ---------------------------------------------------------------------------
# Theme system
# ---------------------------------------------------------------------------
PALETTES = {
    "dark": {
        "bg": "#0A0F1C", "fg": "#EAF2FF", "muted": "#93A4BE", "faint": "#5F728E",
        "spine": "#465A73", "grid": "#CFE0F5",
        "blue": "#60A5FA", "orange": "#FB923C", "green": "#34D399",
        "red": "#F87171", "gold": "#FBBF24", "violet": "#A78BFA",
        "cyan": "#22D3EE", "rose": "#FB7185", "paper": "#0A0F1C",
    },
    "light": {
        "bg": "#FFFFFF", "fg": "#0B1220", "muted": "#52627A", "faint": "#7B8AA0",
        "spine": "#8A9BB2", "grid": "#475569",
        "blue": "#1D4ED8", "orange": "#C2410C", "green": "#047857",
        "red": "#B91C1C", "gold": "#A16207", "violet": "#6D28D9",
        "cyan": "#0E7490", "rose": "#BE123C", "paper": "#FFFFFF",
    },
}

FIG_NAMES = {
    1: "fig2d_01_d6_vs_z3_isotropy_and_zeeman",
    2: "fig2d_02_spectral_dimension_flow",
    3: "fig2d_03_lhc_route_a_vs_route_b",
    4: "fig2d_04_4d_lorentzian_thimble_and_flt",
}

# ---------------------------------------------------------------------------
# Markdown table parser (strict, data-first)
# ---------------------------------------------------------------------------
_SECTIONS_CACHE = {}


def load_sections(relpath):
    if relpath in _SECTIONS_CACHE:
        return _SECTIONS_CACHE[relpath]
    path = RESULTS / relpath
    text = path.read_text(encoding="utf-8")
    sections = {}
    current = None
    for raw in text.splitlines():
        line = raw.rstrip()
        m = re.match(r"^=== (TABLE\s+[^:]+):", line)
        if m:
            current = m.group(1).strip()
            sections[current] = {"title": line, "lines": [], "comments": []}
            continue
        if current is None:
            continue
        if line.startswith("|"):
            sections[current]["lines"].append(line)
        elif line.startswith("#"):
            sections[current]["comments"].append(line)
    for key, sec in sections.items():
        sec["rows"] = _parse_pipe_table(sec["lines"])
    _SECTIONS_CACHE[relpath] = sections
    return sections


def _parse_pipe_table(lines):
    if len(lines) < 2:
        return []
    header = [c.strip() for c in lines[0].strip().strip("|").split("|")]
    rows = []
    for line in lines[2:]:
        cells = [c.strip() for c in line.strip().strip("|").split("|")]
        if len(cells) < len(header):
            cells += [""] * (len(header) - len(cells))
        if len(cells) > len(header):
            cells = cells[:len(header)]
        rows.append(dict(zip(header, cells)))
    return rows


def table(relpath, key):
    return load_sections(relpath)[key]["rows"]


def table_comments(relpath, key):
    return "\n".join(load_sections(relpath)[key]["comments"])


def fnum(value):
    if value is None:
        return float("nan")
    s = str(value).strip().replace("+", "")
    if s.lower() in ("", "none", "n/a", "nan"):
        return float("nan")
    try:
        return float(s)
    except ValueError:
        return float("nan")


# ---------------------------------------------------------------------------
# Plot styling helpers
# ---------------------------------------------------------------------------
def setup_style():
    plt.rcParams.update({
        "font.family": "sans-serif",
        "font.sans-serif": ["Avenir Next", "Helvetica Neue", "DejaVu Sans"],
        "mathtext.fontset": "stix",
        "font.size": 8.5,
        "axes.unicode_minus": False,
        "svg.fonttype": "none",
        "axes.linewidth": 0.8,
        "lines.solid_capstyle": "round",
    })


def style_axes(ax, th, grid=True, minor_grid=True):
    ax.set_facecolor(th["bg"])
    ax.spines["top"].set_visible(False)
    ax.spines["right"].set_visible(False)
    for side in ("left", "bottom"):
        ax.spines[side].set_color(th["spine"])
        ax.spines[side].set_linewidth(0.8)
    ax.tick_params(axis="both", which="major", direction="in", length=4.2,
                   width=0.7, colors=th["fg"], labelsize=7.2)
    ax.tick_params(axis="both", which="minor", direction="in", length=2.2,
                   width=0.5, colors=th["muted"], labelsize=6.2)
    ax.xaxis.label.set_color(th["fg"])
    ax.yaxis.label.set_color(th["fg"])
    if grid:
        ax.grid(True, which="major", color=th["grid"], alpha=0.14, linewidth=0.55)
    if grid and minor_grid:
        ax.grid(True, which="minor", color=th["grid"], alpha=0.08, linewidth=0.35)


def panel_title(ax, text, th, size=8.3, pad=5):
    ax.set_title(text, loc="left", fontsize=size, color=th["fg"],
                 fontweight="semibold", pad=pad)


def add_header(fig, th, title, subtitle, x=0.06, y=0.955):
    if BOOK_PLATE:
        return
    fig.text(x, y, title, color=th["fg"], fontsize=12.8, fontweight="bold",
             ha="left", va="top")
    fig.text(x, y - 0.062, subtitle, color=th["muted"], fontsize=7.3,
             ha="left", va="top")


def add_footer(fig, th, lines, x=0.06, y=0.040, size=6.2, dy=0.022):
    if BOOK_PLATE:
        return
    for i, line in enumerate(lines):
        fig.text(x, y - i * dy, line, color=th["muted"], fontsize=size,
                 ha="left", va="bottom")


def save_figure(fig, theme_name, number, dpi=300):
    outdir = OUT / ("book" if BOOK_PLATE else theme_name)
    outdir.mkdir(parents=True, exist_ok=True)
    stem = FIG_NAMES[number]
    png = outdir / (stem + ".png")
    svg = outdir / (stem + ".svg")
    fig.savefig(png, dpi=dpi, facecolor=fig.get_facecolor())
    fig.savefig(svg, format="svg", facecolor=fig.get_facecolor())
    plt.close(fig)
    return png, svg


# ---------------------------------------------------------------------------
# Data loaders
# ---------------------------------------------------------------------------
def zeeman_scaling():
    rel = "w1_zeeman_wavepacket/tables.txt"
    rows = table(rel, "TABLE 2")
    out = []
    for r in rows:
        val = {
            "L": fnum(r["L"]),
            "V_D6": fnum(r["V_D6"]),
            "Z3": fnum(r["Z3_delta_d"]),
            "D6": fnum(r["D6_fixed_mean"]),
            "D6_aligned": fnum(r["D6_aligned_mean"]),
            "sem": fnum(r["sem"]),
            "gamma_Z3": fnum(r["gamma_Z3"]),
            "gamma_D6": fnum(r["gamma_D6"]),
        }
        if np.isfinite(val["L"]):
            out.append(val)
    out.sort(key=lambda x: x["L"])
    return out


def zeeman_levels(B):
    rel = "w1_zeeman_wavepacket/tables.txt"
    rows = table(rel, "TABLE 1")
    out = {}
    for r in rows:
        if r["grid"] in ("D6", "Z3") and abs(fnum(r["B"]) - B) < 1e-12:
            energies = [float(x) for x in r["E1..E5_rel"].split()]
            out[r["grid"]] = {
                "energies": np.asarray(energies, dtype=float),
                "total_span": fnum(r["total_span"]),
                "span_over_4B": fnum(r["span_over_4B"]),
                "max_spacing_err": fnum(r["max_spacing_err"]),
                "equidist_rel": fnum(r["equidist_rel"]),
            }
    return out


def spectral_data():
    rel = "w9_1_radion_and_acoustic/tables.txt"
    rows = table(rel, "TABLE 3")
    L, d4, ds1, ds2 = [], [], [], []
    for r in rows:
        L.append(fnum(r["Lambda GeV"]))
        d4.append(fnum(r["d_4D"]))
        ds1.append(fnum(r["d_s island1"]))
        ds2.append(fnum(r["d_s island2"]))
    order = np.argsort(L)
    L = np.asarray(L)[order]
    d4 = np.asarray(d4)[order]
    ds1 = np.asarray(ds1)[order]
    ds2 = np.asarray(ds2)[order]
    note = table_comments(rel, "TABLE 3")
    m1 = re.search(r"M_KK island1 = ([0-9.eE+-]+), island2 = ([0-9.eE+-]+)", note)
    m2 = re.search(r"M_lat = ([0-9.eE+-]+)", note)
    if not (m1 and m2):
        raise RuntimeError("Could not parse M_KK / M_lat from Table 3 note")
    return {
        "Lambda": L, "d4D": d4, "ds1": ds1, "ds2": ds2,
        "M_KK1": float(m1.group(1)), "M_KK2": float(m1.group(2)),
        "M_lat": float(m2.group(1)),
    }


def w8_corridor():
    rel = "w8_2_sm_bsm_scan/tables.txt"
    rows = table(rel, "TABLE 1A")
    out = []
    for r in rows:
        out.append({
            "m": fnum(r["m_sigma"]), "lam_s": fnum(r["lam_s"]),
            "sign": int(fnum(r["sign"])),
            "I1_min": fnum(r["I1_min"]), "I1_max": fnum(r["I1_max"]),
            "I2_min": fnum(r["I2_min"]), "I2_max": fnum(r["I2_max"]),
            "dual_min": fnum(r["dual_min"]), "dual_max": fnum(r["dual_max"]),
        })
    verdict_rows = table(rel, "TABLE 2A")
    verdicts = {r["case"]: r["verdict"] for r in verdict_rows}
    return out, verdicts


def route_b():
    rel = "w9_1_radion_and_acoustic/tables.txt"
    rows = table(rel, "TABLE 2a")
    out = {}
    for xi_key in ("0.0000", "0.1667"):
        series = []
        for r in rows:
            if r["xi"] == xi_key:
                series.append({
                    "m": fnum(r["m_phi GeV"]),
                    "lam": fnum(r["Lambda_phi^min TeV"]),
                    "channel": r["dominant_channel"].strip(),
                    "br_jj": fnum(r["BR(jj)"]),
                })
        series.sort(key=lambda x: x["m"])
        out[xi_key] = series
    benchmark = table(rel, "TABLE 1b")
    br_jj_bench = None
    for r in benchmark:
        if "Conformal Radion" in r["model"]:
            br_jj_bench = fnum(r["BR(jj)"])
    return out, br_jj_bench


def thimble_tables():
    rel = "w10_1_lorentzian_4d_qg/tables.txt"
    rows3 = table(rel, "TABLE 3")
    rows4 = table(rel, "TABLE 4")
    t3 = []
    for r in rows3:
        t3.append({
            "q0": fnum(r["q0"]), "q1": fnum(r["q1"]),
            "phase_res": fnum(r["phase_residual"]),
            "res_wdw": fnum(r["res_WDW"]),
        })
    t4 = []
    for r in rows4:
        t4.append({
            "q0": fnum(r["q0"]), "q1": fnum(r["q1"]),
            "ell": int(fnum(r["ell"])),
            "w_damp": fnum(r["w_damp"]),
            "tunneling": r["tunneling"].strip().lower() == "true",
        })
    return t3, t4


# ---------------------------------------------------------------------------
# Figure 1: D6 vs Z3 isotropy + weak-field Zeeman
# ---------------------------------------------------------------------------
def make_fig1(theme_name):
    th = PALETTES[theme_name]
    setup_style()
    fig = plt.figure(figsize=(2400 / 300, 1100 / 300), dpi=300, facecolor=th["bg"])
    if BOOK_PLATE:
        left = fig.add_axes([0.075, 0.13, 0.375, 0.77])
        rtop = fig.add_axes([0.565, 0.61, 0.365, 0.29])
        rbot = fig.add_axes([0.565, 0.14, 0.365, 0.29])
    else:
        left = fig.add_axes([0.075, 0.17, 0.375, 0.57])
        rtop = fig.add_axes([0.565, 0.56, 0.365, 0.22])
        rbot = fig.add_axes([0.565, 0.16, 0.365, 0.22])
    for ax in (left, rtop, rbot):
        style_axes(ax, th)

    # ---- left: O(a^4) convergence
    dat = zeeman_scaling()
    L = np.array([d["L"] for d in dat if np.isfinite(d["D6"]) and np.isfinite(d["Z3"])])
    D6 = np.array([d["D6"] for d in dat if np.isfinite(d["D6"]) and np.isfinite(d["Z3"])])
    Z3 = np.array([d["Z3"] for d in dat if np.isfinite(d["D6"]) and np.isfinite(d["Z3"])])
    sem = np.array([d["sem"] for d in dat if np.isfinite(d["D6"]) and np.isfinite(d["Z3"])])
    last = [d for d in dat if d["L"] == L[-1]][0]
    gamma_d6, gamma_z3 = last["gamma_D6"], last["gamma_Z3"]
    sigma_gap = (last["Z3"] - last["D6"]) / last["sem"]
    left.fill_between(L, D6 - sem, D6 + sem, color=th["blue"], alpha=0.18, lw=0)
    left.plot(L, D6, "o-", color=th["blue"], lw=1.35, ms=4.2,
              label=r"$D_6$ (16-phason mean $\pm$ SEM)")
    left.plot(L, Z3, "s-", color=th["orange"], lw=1.35, ms=4.2,
              label=r"$\mathbb{Z}^3$ cubic lattice")
    left.set_xscale("log")
    left.set_yscale("log")
    left.set_xlim(1.88, 3.16)
    left.set_ylim(2.2e-3, 3.2e-2)
    left.xaxis.set_major_locator(FixedLocator([2.0, 2.5, 3.0]))
    left.xaxis.set_major_formatter(FuncFormatter(lambda x, p: f"{x:.1f}"))
    left.xaxis.set_minor_formatter(NullFormatter())
    left.set_xlabel(r"$L$ (lattice linear size)")
    left.set_ylabel(r"$3d$ fivefold splitting [lattice units]")
    panel_title(left, r"(a) Bulk $O(a^4)$ convergence", th)
    left.legend(loc="lower left", frameon=False, fontsize=6.7,
                labelcolor=th["fg"], handlelength=1.8, borderpad=0.2)
    ann = (r"$\gamma_{D_6} \approx " + f"{gamma_d6:.2f}" + r"$" + "\n" +
           r"$\gamma_{\mathbb{Z}^3} \approx " + f"{gamma_z3:.2f}" + r"$" + "\n" +
           f"$L=3.0$ ($V=10{{,}}353$)" + "\n" + f"$\\Delta = {sigma_gap:.1f}\\sigma$")
    left.text(0.97, 0.95, ann, transform=left.transAxes, ha="right", va="top",
              fontsize=7.1, color=th["fg"], linespacing=1.45,
              bbox=dict(boxstyle="round,pad=0.28", facecolor=th["bg"],
                        edgecolor=th["spine"], alpha=0.82, lw=0.55))

    # ---- right: B = 1e-3 Zeeman multiplets
    B = 1e-3
    lev = zeeman_levels(B)
    z0 = zeeman_levels(0.0)
    d6 = lev["D6"]["energies"]
    z3 = lev["Z3"]["energies"]
    y = np.arange(1, 6)
    for ax, vals, color, title, pct in (
        (rtop, d6, th["blue"], r"(b) $D_6$: 5-fold equal-spaced multiplet", None),
        (rbot, z3, th["orange"], r"(c) $\mathbb{Z}^3$: zero-field fake splitting", None),
    ):
        ax.hlines(y, np.zeros_like(vals), vals, color=color, alpha=0.55, lw=0.9)
        ax.plot(vals, y, "o", color=color, ms=4.2)
        ax.set_yticks(y)
        ax.set_yticklabels([f"$E_{i}$" for i in range(1, 6)])
        ax.set_ylim(0.4, 5.6)
        ax.set_ylabel("level", labelpad=2)
        panel_title(ax, title, th, size=7.6, pad=3)
    rtop.set_xlim(-0.08e-3, 2.78e-3)
    rtop.set_xticks([0, 1e-3, 2e-3])
    rtop.set_xticklabels(["0", "1", "2"])
    rtop.set_xlabel(r"$\Delta E\;[\times 10^{-3}\text{ lattice units}]$", labelpad=1)
    eq = lev["D6"]["equidist_rel"]
    rtop.text(0.97, 0.06,
              f"equidist_rel = {eq:.3e}\nmax spacing err = {lev['D6']['max_spacing_err']:.2e}",
              transform=rtop.transAxes, ha="right", va="bottom", fontsize=6.2,
              color=th["muted"], linespacing=1.4,
              bbox=dict(boxstyle='round,pad=0.18', facecolor=th['bg'], edgecolor='none', alpha=0.72))

    # show B=0 ghost set for Z3
    z3_zero = z0["Z3"]["energies"]
    rbot.plot(z3_zero, y, "o", mfc="none", mec=th["muted"], ms=4.2, mew=0.8)
    rbot.set_xlim(-0.004, 0.118)
    rbot.set_xticks([0, 0.05, 0.10])
    rbot.set_xlabel(r"$\Delta E$ [lattice units]", labelpad=1)
    rbot.text(0.03, 0.17,
              f"$B=0$ fake splitting = ${z3_zero[2]:.3f}$ (ghost / open circles)",
              transform=rbot.transAxes, ha="left", va="bottom", fontsize=6.35,
              color=th["muted"], bbox=dict(boxstyle='round,pad=0.15', facecolor=th['bg'], edgecolor='none', alpha=0.72))
    rbot.text(0.97, 0.82,
              f"$B=10^{{-3}}$ filled · level 3 gap dominates",
              transform=rbot.transAxes, ha="right", va="top", fontsize=6.35,
              color=th["muted"], bbox=dict(boxstyle='round,pad=0.15', facecolor=th['bg'], edgecolor='none', alpha=0.72))

    add_header(fig, th,
               r"D$_6$ quasicrystal vs $\mathbb{Z}^3$: isotropy and weak-field Zeeman response",
               r"3d fivefold splitting scaling (16-phason mean $\pm$ SEM) and five-level Zeeman multiplets at $B=10^{-3}$")
    lev_small = zeeman_levels(1e-4)
    add_footer(fig, th, [
        r"Source: results/w1_zeeman_wavepacket/tables.txt (Tables 1-2) · D6 equidist_rel = " + f"{lev['D6']['equidist_rel']:.3e}" + " at B=1e-3; " + f"{lev_small['D6']['equidist_rel']*100:.4f}% at B=1e-4",
        r"Left: $L\in\{2.0,2.5,3.0\}$; slope labels read from Table 2 $\gamma$ columns; $\Delta$ is the L=3.0 D6-vs-Z$^3$ separation in SEM units.",
    ], y=0.036)
    return fig


# ---------------------------------------------------------------------------
# Figure 2: spectral dimension flow
# ---------------------------------------------------------------------------
def plot_spectral_flow(ax, th, banner=False):
    dat = spectral_data()
    L = dat["Lambda"]
    d4, ds1, ds2 = dat["d4D"], dat["ds1"], dat["ds2"]
    m1, m2, mlat = dat["M_KK1"], dat["M_KK2"], dat["M_lat"]
    style_axes(ax, th)
    # background zones
    fsz = 8.0 if banner else 6.7
    ax.axvspan(1e15, m1, color=th["blue"], alpha=0.055, lw=0)
    ax.axvspan(m1, mlat, color=th["violet"], alpha=0.045, lw=0)
    ax.axvspan(mlat, 1e20, color=th["muted"], alpha=0.055, lw=0)
    for xv in (m1, m2, mlat):
        ax.axvline(xv, color=th["muted"], lw=0.75, ls=(0, (2.5, 3.0)), alpha=0.8)
    ax.plot(L, d4, ls=(0, (1.5, 2.2)), lw=0.95, color=th["muted"], alpha=0.65,
            label=r"$d_{4D}(\Lambda)$")
    ax.plot(L, ds1, "-", lw=1.65, color=th["blue"], label=rf"Island 1 ($4 \to {ds1.max():.3f} \to {ds1[-1]:.3f}$)")
    ax.plot(L, ds2, "-", lw=1.65, color=th["rose"], label=rf"Island 2 ($4 \to {ds2.max():.3f} \to {ds2[-1]:.3f}$)")
    ax.scatter(L, ds1, s=8, color=th["blue"], alpha=0.85, zorder=4)
    ax.scatter(L, ds2, s=8, color=th["rose"], alpha=0.85, zorder=4)
    ax.set_xscale("log")
    ax.set_xlim(1e15, 1e20)
    ax.set_ylim(0.0, 7.75)
    ax.set_xticks([1e15, 1e16, 1e17, 1e18, 1e19, 1e20])
    ax.set_xlabel(r"$\Lambda$ [GeV]", labelpad=2)
    ax.set_ylabel(r"$d_s(\Lambda)$", labelpad=2)
    ax.set_yticks([0, 1, 2, 3, 4, 5, 6, 7])
    # band labels
    yl = 7.50
    ax.text(math.sqrt(1e15 * m1), yl, "4D macroscopic", color=th["muted"],
            fontsize=fsz * 0.92, ha="center", va="top")
    ax.text(math.sqrt(m1 * mlat), yl, "Higher-dim unfolding", color=th["muted"],
            fontsize=fsz * 0.92, ha="center", va="top")
    ax.text(math.sqrt(mlat * 1e20), yl, "UV cutoff closure", color=th["muted"],
            fontsize=fsz * 0.92, ha="center", va="top")
    # threshold labels at bottom, rotated
    labels = [(m1, r"$M_{\mathrm{KK,1}}=1.9166\times10^{17}$"),
              (m2, r"$M_{\mathrm{KK,2}}=3.576\times10^{17}$"),
              (mlat, r"$M_{\mathrm{lat}}^{\mathrm{UV}}=2.255\times10^{18}$")]
    for xv, txt in labels:
        ax.text(xv, 0.28, txt, rotation=90, ha="right", va="bottom",
                fontsize=fsz * 0.84, color=th["muted"], alpha=0.95)
    # peak annotations
    i1 = int(np.nanargmax(ds1)); i2 = int(np.nanargmax(ds2))
    ax.annotate(f"{ds1[i1]:.3f}", xy=(L[i1], ds1[i1]), xytext=(16, 8),
                textcoords="offset points", fontsize=fsz,
                color=th["blue"], fontweight="bold",
                arrowprops=dict(arrowstyle="-", color=th["blue"], lw=0.7))
    ax.annotate(f"{ds2[i2]:.3f}", xy=(L[i2], ds2[i2]), xytext=(-34, -38),
                textcoords="offset points", fontsize=fsz,
                color=th["rose"], fontweight="bold",
                arrowprops=dict(arrowstyle="-", color=th["rose"], lw=0.7))
    leg = ax.legend(loc="lower left", bbox_to_anchor=(0.012, 0.05), frameon=False,
                    fontsize=fsz, labelcolor=th["fg"], handlelength=2.0,
                    borderpad=0.2, labelspacing=0.45)
    return dat


def make_fig2(theme_name):
    th = PALETTES[theme_name]
    setup_style()
    fig = plt.figure(figsize=(2200 / 300, 1250 / 300), dpi=300, facecolor=th["bg"])
    if BOOK_PLATE:
        ax = fig.add_axes([0.085, 0.14, 0.86, 0.78])
    else:
        ax = fig.add_axes([0.085, 0.145, 0.86, 0.625])
    dat = plot_spectral_flow(ax, th)
    add_header(fig, th,
               r"Spectral dimension flow: $4 \to 6.32 \to 0$ across the UV islands",
               r"$d_s(\Lambda)=d_{4D}(\Lambda)+d_\perp(\Lambda)$ · 16-point log grid · $M_{\mathrm{KK,1}}=1.9166\times10^{17}$ GeV, $M_{\mathrm{KK,2}}=3.576\times10^{17}$ GeV, $M_{\mathrm{lat}}^{\mathrm{UV}}=2.255\times10^{18}$ GeV")
    add_footer(fig, th, [
        r"Source: results/w9_1_radion_and_acoustic/tables.txt (Table 3) · peaks " + f"{dat['ds1'].max():.3f} (island 1) / {dat['ds2'].max():.3f} (island 2) · endpoint " + f"{dat['ds1'][-1]:.3f} / {dat['ds2'][-1]:.3f}",
        r"Zones are guides to the eye; vertical dotted lines mark the two KK thresholds and the UV lattice cutoff.",
    ])
    return fig


# ---------------------------------------------------------------------------
# Figure 3: LHC Route A vs Route B
# ---------------------------------------------------------------------------
def make_fig3(theme_name):
    th = PALETTES[theme_name]
    setup_style()
    fig = plt.figure(figsize=(2400 / 300, 1100 / 300), dpi=300, facecolor=th["bg"])
    if BOOK_PLATE:
        axL = fig.add_axes([0.075, 0.16, 0.375, 0.76])
        axR = fig.add_axes([0.555, 0.16, 0.385, 0.76])
    else:
        axL = fig.add_axes([0.075, 0.195, 0.375, 0.535])
        axR = fig.add_axes([0.555, 0.195, 0.385, 0.535])
    style_axes(axL, th)
    style_axes(axR, th)

    # ---- Route A
    rows, verdicts = w8_corridor()
    ms = sorted({r["m"] for r in rows if np.isfinite(r["m"])})
    env1_lo, env1_hi, env2_lo, env2_hi = [], [], [], []
    for m in ms:
        rr = [r for r in rows if r["m"] == m]
        i1lo = [r["I1_min"] for r in rr if np.isfinite(r["I1_min"])]
        i1hi = [r["I1_max"] for r in rr if np.isfinite(r["I1_max"])]
        i2lo = [r["I2_min"] for r in rr if np.isfinite(r["I2_min"])]
        i2hi = [r["I2_max"] for r in rr if np.isfinite(r["I2_max"])]
        env1_lo.append(min(i1lo) if i1lo else np.nan)
        env1_hi.append(max(i1hi) if i1hi else np.nan)
        env2_lo.append(min(i2lo) if i2lo else np.nan)
        env2_hi.append(max(i2hi) if i2hi else np.nan)
    ms = np.asarray(ms)
    env1_lo, env1_hi = np.asarray(env1_lo), np.asarray(env1_hi)
    env2_lo, env2_hi = np.asarray(env2_lo), np.asarray(env2_hi)
    good1 = np.isfinite(env1_lo) & np.isfinite(env1_hi)
    good2 = np.isfinite(env2_lo) & np.isfinite(env2_hi)
    axL.fill_between(ms[good1], env1_lo[good1], env1_hi[good1], color=th["blue"],
                     alpha=0.22, lw=0, label="UV island 1 (dual corridor)")
    axL.fill_between(ms[good2], env2_lo[good2], env2_hi[good2], color=th["orange"],
                     alpha=0.22, lw=0, label="UV island 2 (dual corridor)")
    axL.plot(ms[good1], 0.5 * (env1_lo[good1] + env1_hi[good1]), color=th["blue"],
             lw=0.9, alpha=0.85)
    axL.plot(ms[good2], 0.5 * (env2_lo[good2] + env2_hi[good2]), color=th["orange"],
             lw=0.9, alpha=0.85)
    mref = np.logspace(1.94, math.log10(3200), 250)
    axL.plot(mref, 110.0 / mref, ls="--", lw=1.0, color=th["muted"],
             label="reference: $m_\\sigma|\\sin\\theta|=110$ GeV")
    # excluded / corridor bands
    axL.axvspan(91, 99, color=th["red"], alpha=0.045, lw=0)
    axL.axvspan(150, 500, color=th["red"], alpha=0.045, lw=0)
    axL.axvspan(750, 1500, color=th["green"], alpha=0.055, lw=0)
    for x0, x1, _c in ((91, 99, th["red"]), (150, 500, th["red"])):
        axL.add_patch(Rectangle((x0, 0.025), x1 - x0, 0.625, transform=axL.get_xaxis_transform()
                                if False else axL.transData, fill=False,
                                hatch="//", edgecolor=_c, alpha=0.09,
                                linewidth=0.0, zorder=1))
    axL.set_xscale("log")
    axL.set_yscale("log")
    axL.set_xlim(90, 3200)
    axL.set_ylim(0.025, 0.65)
    axL.set_xlabel(r"$m_\sigma$ [GeV]", labelpad=2)
    axL.set_ylabel(r"$|\sin\theta|$", labelpad=2)
    axL.set_xticks([100, 200, 500, 1000, 2000, 3000])
    axL.get_xaxis().set_major_formatter(FuncFormatter(lambda x, p: f"{x:.0f}"))
    axL.get_xaxis().set_minor_formatter(NullFormatter())
    axL.set_yticks([0.03, 0.05, 0.1, 0.2, 0.4])
    axL.get_yaxis().set_major_formatter(FuncFormatter(lambda x, p: (f"{x:g}")) )
    axL.get_yaxis().set_minor_formatter(NullFormatter())
    # Pos-1000 / Neg-1000 from Table 1A (lam_s=0.18)
    for sign, color, marker, label, xytext in (
        (+1, th["blue"], "o", "Pos-1000", (1180, 0.36)),
        (-1, th["orange"], "D", "Neg-1000", (1480, 0.24)),
    ):
        cand = [r for r in rows if abs(r["m"] - 1000.0) < 1e-6 and r["sign"] == sign and abs(r["lam_s"] - 0.18) < 1e-6]
        r = cand[0]
        ymid = 0.5 * (r["dual_min"] + r["dual_max"])
        xpos = 1000.0 * (0.94 if sign > 0 else 1.06)
        axL.errorbar([xpos], [ymid], yerr=[[ymid - r["dual_min"]], [r["dual_max"] - ymid]],
                     fmt=marker, color=color, ms=5.0, capsize=2, lw=1.0, zorder=6)
        axL.annotate(label, xy=(xpos, ymid), xytext=xytext, textcoords="data",
                     fontsize=6.8, color=color, fontweight="bold", ha="left", va="center",
                     bbox=dict(boxstyle='round,pad=0.14', facecolor=th['bg'], edgecolor='none', alpha=0.7),
                     arrowprops=dict(arrowstyle='-', color=color, lw=0.7, shrinkA=0, shrinkB=2))
    # annotations in bands
    axL.text(95, 0.042, "95 GeV", rotation=90, fontsize=6.0, color=th["red"],
             ha="center", va="bottom", alpha=0.9)
    axL.text(273, 0.030, "150–500 excluded", rotation=90, fontsize=6.0, color=th["red"],
             ha="center", va="bottom", alpha=0.9)
    axL.text(1060, 0.030, "750–1500 corridor", rotation=90, fontsize=6.0, color=th["green"],
             ha="center", va="bottom", alpha=0.95)
    axL.legend(loc="upper left", frameon=True, facecolor=th["bg"], edgecolor=th["spine"],
               framealpha=0.85, fontsize=5.8, labelcolor=th["fg"],
               handlelength=1.6, borderpad=0.3, labelspacing=0.28)
    panel_title(axL, "(a) Route A · renormalizable desert singlet", th, size=8.0)

    # ---- Route B
    rb, br_bench = route_b()
    colors = {"0.0000": th["muted"], "0.1667": th["orange"]}
    markers = {"hh": "o", "ZZ": "s", "gamma gamma": "^"}
    for key, series in rb.items():
        m = np.array([s["m"] for s in series])
        lam = np.array([s["lam"] for s in series])
        vals = [s["lam"] for s in series]
        axR.plot(m, lam, "-", lw=1.25, color=colors[key], alpha=0.85,
                 label=("ξ = 0 minimal radion" if key == "0.0000" else "ξ = 1/6 conformal shadow"))
        for s in series:
            axR.scatter([s["m"]], [s["lam"]], s=28, marker=markers.get(s["channel"], "o"),
                        facecolor=colors[key], edgecolor=th["bg"], linewidth=0.5, zorder=5)
    axR.set_xscale("log")
    axR.set_xlim(220, 3300)
    axR.set_ylim(0.0, 18.5)
    axR.set_xlabel(r"$m_\phi$ [GeV]", labelpad=2)
    axR.set_ylabel(r"$\Lambda_\phi^{\min}$ [TeV]", labelpad=2)
    axR.set_xticks([250, 500, 1000, 2000, 3000])
    axR.get_xaxis().set_major_formatter(FuncFormatter(lambda x, p: f"{x:.0f}"))
    axR.get_xaxis().set_minor_formatter(NullFormatter())
    # annotation for the 1000 GeV ZZ point (xi=1/6)
    s1000 = [s for s in rb["0.1667"] if abs(s["m"] - 1000.0) < 1e-6][0]
    axR.annotate(f"ZZ · {s1000['lam']:.3f} TeV", xy=(1000, s1000["lam"]),
                 xytext=(-82, 24), textcoords="offset points", fontsize=6.4,
                 color=th["orange"], fontweight="bold",
                 arrowprops=dict(arrowstyle="-", color=th["orange"], lw=0.7))
    # gamma gamma region
    axR.axvspan(1500, 3000, color=th["gold"], alpha=0.05, lw=0)
    gamma_vals = [s["lam"] for s in rb["0.1667"] if s["channel"] == "gamma gamma"]
    if gamma_vals:
        axR.text(1680, 4.5, "1500–3000 GeV:\n$\\gamma\\gamma$ channel", fontsize=6.3,
                 color=th["gold"], ha="left", va="center")
    # BR(jj) annotation from tables
    br_min = br_bench if br_bench is not None else min(s["br_jj"] for s in rb["0.1667"])
    br_max = max(s["br_jj"] for s in rb["0.1667"])
    axR.text(0.975, 0.065, f"BR(jj) = {br_min*100:.1f}% " + r"$\to$" + f" {br_max*100:.1f}%",
             transform=axR.transAxes, ha="right", va="bottom", fontsize=6.4,
             color=th["fg"], bbox=dict(boxstyle='round,pad=0.18', facecolor=th['bg'],
                                       edgecolor='none', alpha=0.78))
    # legends
    handles = [Line2D([0], [0], color=colors["0.0000"], lw=1.2, label="ξ = 0 minimal radion"),
               Line2D([0], [0], color=colors["0.1667"], lw=1.2, label="ξ = 1/6 conformal shadow")]
    for ch, mk in (("hh", "o"), ("ZZ", "s"), ("γ γ", "^")):
        key = "gamma gamma" if ch == "γ γ" else ch
        handles.append(Line2D([0], [0], marker=markers[key], color=th["fg"], ls="none",
                              ms=4.0, label=ch))
    axR.legend(handles=handles, loc="upper left", frameon=False, fontsize=5.8,
               labelcolor=th["fg"], handlelength=1.5, borderpad=0.15,
               labelspacing=0.28, ncol=2, columnspacing=0.8)
    panel_title(axR, "(b) Route B · dim-5 warped radion EFT", th, size=8.0)

    add_header(fig, th,
               "The LHC fate of two UV completions: Route A vs Route B",
               r"Heavy singlet razor corridors and warped-radion lower bounds at $\Lambda_\phi^{\min}$ (sim-v0.9.3)")
    note = "Route A (renormalizable singlet) and Route B (dim-5 warped radion EFT) are mutually exclusive branches"
    if not BOOK_PLATE:
        fig.text(0.06, 0.052, note, color=th["fg"], fontsize=6.3, fontweight="bold", ha="left", va="bottom")
    add_footer(fig, th, [
        r"Source: results/w8_2_sm_bsm_scan/tables.txt (Table 1A) + results/w9_1_radion_and_acoustic/tables.txt (Table 2a; benchmark BR(jj) Table 1b)",
        r"95 GeV excluded on both branches: Z2-broken fails vacuum stability (w8_2 Table 2A); Z2-conserving fails T=0 global EW vacuum (m_sigma > 114.34 GeV, w8_3 Table 1).",
    ], y=0.030, size=5.4, dy=0.017)
    return fig


# ---------------------------------------------------------------------------
# Figure 4: complex N-plane thimble + FLT audit
# ---------------------------------------------------------------------------
LAMBDA_COSMO = 1.0
CURVATURE_K = 1.0
Q0 = 0.0
Q1 = 6.0


def halliwell_s0(n):
    qbar = 0.5 * (Q0 + Q1)
    dq = Q1 - Q0
    return (LAMBDA_COSMO ** 2) * n ** 3 / 36.0 + (3.0 * CURVATURE_K - LAMBDA_COSMO * qbar) * n - 3.0 * dq ** 2 / (4.0 * n)


def halliwell_h(n):
    return 1j * halliwell_s0(n)


def halliwell_s0_prime(n):
    qbar = 0.5 * (Q0 + Q1)
    dq = Q1 - Q0
    return (LAMBDA_COSMO ** 2) * n ** 2 / 12.0 + (3.0 * CURVATURE_K - LAMBDA_COSMO * qbar) + 3.0 * dq ** 2 / (4.0 * n ** 2)


def halliwell_h_prime(n):
    return 1j * halliwell_s0_prime(n)


def halliwell_h_double_prime(n):
    dq = Q1 - Q0
    return 1j * ((LAMBDA_COSMO ** 2) * n / 6.0 - 3.0 * dq ** 2 / (2.0 * n ** 3))


def saddle_points():
    qbar = 0.5 * (Q0 + Q1)
    dq = Q1 - Q0
    coeffs = [LAMBDA_COSMO ** 2 / 12.0,
              (3.0 * CURVATURE_K - LAMBDA_COSMO * qbar),
              3.0 * dq ** 2 / 4.0]
    z2 = np.roots(coeffs)
    roots = []
    for z in z2:
        sr = cmath.sqrt(z)
        roots.extend([sr, -sr])
    # classify by quadrant
    def pick(re_sign, im_sign):
        cand = [r for r in roots if re_sign * r.real > 0 and im_sign * r.imag > 0]
        return min(cand, key=lambda r: abs(r.imag - 3.0) + abs(r.real - 3.0))
    return {"N1": pick(+1, +1), "N2": pick(+1, -1),
            "N3": pick(-1, +1), "N4": pick(-1, -1)}


def _flow_rhs(n):
    p = halliwell_h_prime(n)
    mag = abs(p)
    if mag == 0.0 or not np.isfinite(mag):
        return complex(np.nan, np.nan)
    return -(complex(p.real, -p.imag) * (1.0 / mag))


def _rk4_step(n, ds):
    k1 = _flow_rhs(n)
    k2 = _flow_rhs(n + 0.5 * ds * k1)
    k3 = _flow_rhs(n + 0.5 * ds * k2)
    k4 = _flow_rhs(n + ds * k3)
    return n + ds * (k1 + 2.0 * k2 + 2.0 * k3 + k4) / 6.0


def thimble_path(ns):
    hs = halliwell_h(ns)
    hpp = halliwell_h_double_prime(ns)
    phi = 0.5 * (math.pi - cmath.phase(hpp))
    eps0 = 1e-3
    delta = cmath.exp(1j * phi) * eps0

    def trace(delta_):
        n = ns + delta_
        pts = [ns, n]
        ds = 0.008
        for _ in range(30000):
            n = _rk4_step(n, ds)
            if not np.isfinite(n):
                break
            pts.append(n)
            if halliwell_h(n).real - hs.real < -90.0:
                break
            if abs(n) < 0.14 or abs(n) > 12.0:
                break
        return np.asarray(pts, dtype=complex)

    plus = trace(delta)
    minus = trace(-delta)
    return np.concatenate([minus[::-1], plus[1:]])


def plot_thimble_plane(ax, th, banner=False):
    style_axes(ax, th, minor_grid=False)
    # complex-plane background Re(i S0)
    re = np.linspace(-5.4, 8.3, 340)
    im = np.linspace(-5.4, 5.6, 270)
    X, Y = np.meshgrid(re, im)
    N = X + 1j * Y
    with np.errstate(divide="ignore", invalid="ignore"):
        Z = np.real(1j * halliwell_s0(N))
    Z = np.ma.masked_where(np.abs(N) < 0.32, Z)
    levels = np.linspace(-16.0, 16.0, 33)
    cmap = plt.get_cmap("RdBu_r")
    cf = ax.contourf(X, Y, Z, levels=levels, cmap=cmap, extend="both", antialiased=True)
    ax.contour(X, Y, Z, levels=levels[::3], colors=th["fg"], linewidths=0.22, alpha=0.14)
    # saddles
    sp = saddle_points()
    thim = thimble_path(sp["N1"])
    # clip to plotting frame
    m = (thim.real >= -5.2) & (thim.real <= 8.2) & (thim.imag >= -5.2) & (thim.imag <= 5.4)
    thim = thim[m]
    if banner:
        lw_thim, lw_axis, fs = 2.0, 1.3, 8.8
        fs_small = 7.7
    else:
        lw_thim, lw_axis, fs = 1.35, 0.9, 6.9
        fs_small = 6.0
    ax.plot(thim.real, thim.imag, color=th["gold"], lw=lw_thim, zorder=7,
            label=r"$\mathcal{J}_1$ steepest-descent thimble")
    # positive real axis arrow
    ax.annotate("", xy=(7.95, 0.0), xytext=(0.18, 0.0),
                arrowprops=dict(arrowstyle="-|>", color=th["fg"], lw=lw_axis, alpha=0.75,
                                mutation_scale=8))
    ax.text(7.9, 0.28, r"$0^+ \rightarrow \infty$", fontsize=fs_small, color=th["fg"],
            ha="right", va="bottom", alpha=0.9,
            bbox=dict(boxstyle='round,pad=0.14', facecolor=th['bg'], edgecolor='none', alpha=0.62))
    # saddle markers and labels
    for name, (dx, dy), highlight in (
        ("N1", (0.28, 0.25), True), ("N2", (0.28, -0.55), True),
        ("N3", (-0.32, 0.36), False), ("N4", (-0.32, 0.36), False),
    ):
        z = sp[name]
        if highlight:
            col = th["gold"] if name == "N1" else th["cyan"]
            ax.plot(z.real, z.imag, marker="*", ms=11 if banner else 8.5,
                    color=col, markeredgecolor=th["bg"], markeredgewidth=0.6, zorder=9)
            if name == "N1":
                lab = (r"$N_1$ Vilenkin" + ("\n" + r"($n_1=1$)" if not banner else ""))
            else:
                lab = (r"$N_2$ Hartle–Hawking" + ("\n" + r"($n_2=0$)" if not banner else ""))
            ax.text(z.real + dx, z.imag + dy, lab, color=col, fontsize=fs_small,
                    fontweight="bold", ha="left", va="center", zorder=10,
                    bbox=dict(boxstyle="round,pad=0.16", facecolor=th["bg"],
                              edgecolor="none", alpha=0.65))
        else:
            ax.plot(z.real, z.imag, marker="o", ms=3.4 if not banner else 4.5,
                    color=th["muted"], alpha=0.8, zorder=8)
            ax.text(z.real + dx * 0.8, z.imag + dy * 0.8, name, color=th["fg"],
                    fontsize=fs_small * 0.95, ha="center", va="center", alpha=0.95,
                    bbox=dict(boxstyle='round,pad=0.14', facecolor=th['bg'], edgecolor='none', alpha=0.62))
    ax.axhline(0, color=th["spine"], lw=0.5, alpha=0.6)
    ax.axvline(0, color=th["spine"], lw=0.5, alpha=0.6)
    ax.set_xlim(-5.2, 8.2)
    ax.set_ylim(-5.2, 5.4)
    ax.set_aspect("equal", adjustable="box")
    ax.set_xlabel(r"$\mathrm{Re}\,N$", labelpad=2, fontsize=fs)
    ax.set_ylabel(r"$\mathrm{Im}\,N$", labelpad=1, fontsize=fs)
    ax.tick_params(labelsize=fs_small)
    # S0 formula caption inside left-bottom empty corner
    ax.text(0.025, 0.025,
            r"$S_0(N)=\frac{\Lambda^2}{36}N^3+(3k-\Lambda\bar q)N-\frac{3(\Delta q)^2}{4N}$" + "\n" +
            r"$k=1,\ \Lambda=1,\ \hbar=1,\ q_0=0,\ q_1=6$",
            transform=ax.transAxes, ha="left", va="bottom", fontsize=fs_small * 0.86,
            color=th["fg"], alpha=0.9, linespacing=1.35,
            bbox=dict(boxstyle="round,pad=0.22", facecolor=th["bg"], edgecolor=th["spine"],
                      alpha=0.66, lw=0.45))
    return cf, thim


def make_fig4(theme_name):
    th = PALETTES[theme_name]
    setup_style()
    fig = plt.figure(figsize=(2400 / 300, 1100 / 300), dpi=300, facecolor=th["bg"])
    if BOOK_PLATE:
        axL = fig.add_axes([0.065, 0.14, 0.365, 0.78])
        cax = fig.add_axes([0.432, 0.14, 0.011, 0.78])
        axR = fig.add_axes([0.555, 0.14, 0.39, 0.78])
    else:
        axL = fig.add_axes([0.065, 0.145, 0.365, 0.59])
        cax = fig.add_axes([0.432, 0.145, 0.011, 0.59])
        axR = fig.add_axes([0.555, 0.145, 0.39, 0.59])
    cf, _ = plot_thimble_plane(axL, th)
    cb = fig.colorbar(cf, cax=cax, ticks=[-12, -6, 0, 6, 12])
    cb.set_label(r"$\mathrm{Re}(iS_0)$", fontsize=6.8, color=th["fg"], labelpad=4)
    cb.ax.tick_params(labelsize=6.0, colors=th["muted"], direction="in", length=2.2, width=0.5)
    cb.outline.set_edgecolor(th["spine"])
    cb.outline.set_linewidth(0.6)
    panel_title(axL, r"(a) Complex $N$-plane thimble (zero Wick rotation)", th, size=8.0)

    # Right: FLT stability audit
    style_axes(axR, th)
    t3, t4 = thimble_tables()
    colors = {0: th["blue"], 2: th["orange"], 6: th["green"]}
    markers = {0: "o", 2: "s", 6: "^"}
    for ell in (0, 2, 6):
        rr = sorted([r for r in t4 if r["ell"] == ell], key=lambda r: r["q0"])
        q = np.array([r["q0"] for r in rr])
        w = np.array([r["w_damp"] for r in rr])
        axR.plot(q, w, "-", lw=1.15, color=colors[ell], alpha=0.9,
                 label=f"$\\ell={ell}$")
        axR.plot(q, w, marker=markers[ell], ls="none", ms=4.1, color=colors[ell],
                 markeredgecolor=th["bg"], markeredgewidth=0.45)
    axR.axvspan(0.0, 3.0, color=th["red"], alpha=0.055, lw=0)
    axR.axvline(3.0, color=th["fg"], lw=0.9, ls="--", alpha=0.7)
    axR.axhline(0.0, color=th["fg"], lw=0.7, alpha=0.55)
    axR.set_yscale("symlog", linthresh=0.1, linscale=0.35)
    axR.set_xlim(0.0, 3.62)
    axR.set_ylim(-28.0, 0.35)
    axR.set_xlabel(r"initial sphere area $q_0$", labelpad=2)
    axR.set_ylabel(r"$w_{\mathrm{damp}}$  (symlog)", labelpad=2)
    axR.text(2.94, -24.5, r"$q_{\mathrm{neck}}=3.0$", rotation=90,
             ha='right', va='bottom', fontsize=6.0, color=th['muted'])
    axR.text(0.06, 0.30, r"$w_{\mathrm{damp}}<0$: FLT inverse-Gaussian instability",
             transform=axR.transAxes, ha="left", va="bottom", fontsize=5.8, color=th["red"],
             bbox=dict(boxstyle='round,pad=0.16', facecolor=th['bg'], edgecolor='none', alpha=0.55))
    axR.annotate(r"$q_0=3.50,\ w_{\mathrm{damp}}=0$" + "\n" + r"unitary Lorentzian bounce",
                 xy=(3.5, 0.0), xytext=(2.15, 0.13), textcoords="data",
                 fontsize=5.8, color=th["fg"], ha="left", va="center",
                 bbox=dict(boxstyle='round,pad=0.16', facecolor=th['bg'], edgecolor='none', alpha=0.72),
                 arrowprops=dict(arrowstyle='-', color=th['fg'], lw=0.65, alpha=0.7))
    axR.legend(loc="upper left", frameon=False, fontsize=6.4, labelcolor=th["fg"],
               handlelength=1.6, borderpad=0.15, labelspacing=0.25)
    panel_title(axR, "(b) FLT perturbative stability audit", th, size=8.0)

    phase_max = max(r["phase_res"] for r in t3)
    wdw_max = max(r["res_wdw"] for r in t3)
    add_header(fig, th,
               "4D Lorentzian quantum gravity without Wick rotation",
               r"Picard–Lefschetz thimble at $q_0=0,\ q_1=6$ (Table 3) and the honest FLT damping audit (Table 4)")
    add_footer(fig, th, [
        r"Source: results/w10_1_lorentzian_4d_qg/tables.txt (Tables 3–4) · " +
        f"phase_res ≤ {phase_max:.1e} · 1-DOF isotropic WDW res ≤ {wdw_max:.2e}",
        r"$S_0(N)$ is the exact Halliwell on-shell action with $k=1,\Lambda=1,\hbar=1$; the background is $\mathrm{Re}(iS_0)$.",
    ])
    return fig


# ---------------------------------------------------------------------------
# CLI
# ---------------------------------------------------------------------------
def main():
    ap = argparse.ArgumentParser(description="Phase V3 2D money figures")
    ap.add_argument("--theme", default="both", choices=["dark", "light", "both"])
    ap.add_argument("--only", default="1,2,3,4")
    ap.add_argument("--book-plate", action="store_true", help="emit clean book plates to docs/assets/showcase/book (light theme)")
    args = ap.parse_args()
    global BOOK_PLATE
    BOOK_PLATE = args.book_plate
    themes = ["light"] if args.book_plate else (["dark", "light"] if args.theme == "both" else [args.theme])
    numbers = [int(x) for x in args.only.split(",") if x.strip()]
    makers = {1: make_fig1, 2: make_fig2, 3: make_fig3, 4: make_fig4}
    for num in numbers:
        for th in themes:
            fig = makers[num](th)
            png, svg = save_figure(fig, th, num)
            print(f"[OK] fig2d_{num}: {png} ({Image.open(png).size}) + {svg}")


if __name__ == "__main__":
    main()
