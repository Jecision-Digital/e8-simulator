# Phase V1 hero renders for the e8-simulator showcase.
# Reads results/vtu/*.vtu only; writes PNGs under docs/assets/showcase/{dark,light}/.
import argparse
import os
import sys
import tempfile
import time
from pathlib import Path

os.environ['MPLCONFIGDIR'] = os.path.join(tempfile.gettempdir(), 'e8_viz_mpl')
Path(os.environ['MPLCONFIGDIR']).mkdir(parents=True, exist_ok=True)

import numpy as np
import pyvista as pv
from PIL import Image
from matplotlib.patches import Rectangle
from matplotlib.colors import to_hex

sys.path.insert(0, str(Path(__file__).resolve().parent))
from vtu_engine import (THEMES, load_vtu, reconstruct_grid, grid_array, get_cmaps,
                        add_cage, add_point_cloud, add_lattice_edges, clip_octant,
                        add_isosurface, add_slice_plane, add_slice_contours, add_ring_pair,
                        add_hedgehog_arrows, add_volume_layer, configure_camera,
                        add_three_point_lights, camera_basis_from_direction, camera_direction,
                        project_to_pixels, finalize_render, capture_layer, make_plotter,
                        hud_text, hud_colorbar, hud_trihedron, hud_scale_bar,
                        pick_scale_length, save_contact_sheet, smooth_mesh)

ROOT = Path(__file__).resolve().parents[2]
VTU_DIR = ROOT / 'results' / 'vtu'
OUT_ROOT = ROOT / 'docs' / 'assets' / 'showcase'
SIZE = (2400, 1800)
BOOK_PLATE = False


def opacity_curve(points, n=128):
    xs = np.array([p[0] for p in points], dtype=np.float64)
    ys = np.array([p[1] for p in points], dtype=np.float64)
    grid = np.linspace(0.0, 1.0, n)
    return np.interp(grid, xs, ys)


def fmt_val(v):
    return f'{v:.4g}'


def draw_header(ax, W, H, theme, dpi, kicker, title, subtitle, invariant, title_size=46):
    if BOOK_PLATE:
        return
    x = 96
    hud_text(ax, x, 60, kicker, 17, theme['kicker'], dpi=dpi, weight='semibold', alpha=0.95)
    hud_text(ax, x, 90, title, title_size, theme['text'], dpi=dpi, weight='bold', alpha=1.0)
    hud_text(ax, x, 160, subtitle, 22, theme['text_muted'], dpi=dpi, alpha=0.96)
    hud_text(ax, x, 200, invariant, 17, theme['text_muted'], dpi=dpi, family='Menlo', alpha=0.92)


def draw_footer_notes(ax, W, H, theme, dpi, lines, color=None):
    if BOOK_PLATE:
        return
    color = color or theme['text_muted']
    y = H - 58
    for line in reversed(lines):
        hud_text(ax, W - 92, y, line, 13.5, color, dpi=dpi, family='Menlo',
                 alpha=0.78, ha='right', va='bottom')
        y -= 24


def draw_nav(ax, W, H, theme, dpi, camera_info, px_per_unit):
    hud_trihedron(ax, 118, H - 142, 50, camera_info, theme, dpi=dpi)
    length_world, length_px = pick_scale_length(px_per_unit, target_px=150.0)
    hud_scale_bar(ax, 248, H - 100, length_px, f'{length_world:g} a₀', theme, dpi=dpi)


def draw_legend_item(ax, x, y, color, label, theme, dpi, width=24, size=15):
    ax.plot([x, x + width], [y, y], color=color, lw=3.5, alpha=0.95,
            solid_capstyle='round', zorder=12)
    hud_text(ax, x + width + 12, y, label, size, theme['text_muted'], dpi=dpi,
             family='Menlo', va='center', alpha=0.95)


def crop_book_plate(path, pad=36, verify_nav=True):
    """Crop a book plate to its content bounding box, keeping the nav and scale bar."""
    path = Path(path)
    with Image.open(path) as im:
        arr = np.asarray(im.convert('RGB'))
    H, W = arr.shape[:2]
    if verify_nav:
        region = arr[max(0, H - 220):max(0, H - 20), 30:min(W, 520)]
        if not np.any(region < 245):
            raise RuntimeError(f'bottom-left nav/scale not detected before crop: {path}')
    mask = np.any(arr < 252, axis=2)
    ys, xs = np.where(mask)
    if len(xs) == 0:
        raise RuntimeError(f'book plate is blank: {path}')
    x0 = max(0, int(xs.min()) - pad)
    x1 = min(W, int(xs.max()) + 1 + pad)
    y0 = max(0, int(ys.min()) - pad)
    y1 = min(H, int(ys.max()) + 1 + pad)
    with Image.open(path) as im:
        im.crop((x0, y0, x1, y1)).save(path, optimize=True)
    return path


def crop_cover_plate(path, top=240, bottom=80):
    """Keep the approved landscape cover framing for the pure cover plate."""
    path = Path(path)
    with Image.open(path) as im:
        W, H = im.size
        im.crop((0, top, W, H - bottom)).save(path, optimize=True)
    return path


# ---------------------------------------------------------------------------
# Data bundles
# ---------------------------------------------------------------------------
def build_bundles(only=None, n_grid=128):
    only = set(only) if only else {'c3', 'm2', 'qg2b', 'w8'}
    bundles = {}
    if 'c3' in only:
        data = load_vtu(VTU_DIR / 'c3.vtu', ['d_wave_mode0', 'd_wave_density'])
        recon = reconstruct_grid(data, ['d_wave_mode0', 'd_wave_density'],
                                 n_grid=n_grid, method='rbf',
                                 mask_radius=data['radius'], outside_mode='zero',
                                 clip_to_data=True)
        bundles['c3'] = {'data': data, 'recon': recon}
    if 'm2' in only:
        data = load_vtu(VTU_DIR / 'm2_hedgehog.vtu', ['higgs_norm', 'mag_energy_density'])
        active = (data['fields']['higgs_norm'] > 0) | (data['fields']['mag_energy_density'] > 0)
        active_pts = data['points'][active]
        active_r = float(np.linalg.norm(active_pts, axis=1).max())
        data_active = {
            'points': active_pts,
            'fields': {f: data['fields'][f][active] for f in data['fields']},
            'radius': active_r,
        }
        recon = reconstruct_grid(data_active, ['higgs_norm', 'mag_energy_density'],
                                 n_grid=n_grid, method='rbf', rbf_smoothing=1e-4,
                                 box_radius=4.35, mask_radius=active_r,
                                 outside_mode='zero', clip_to_data=True)
        bundles['m2'] = {'data': data, 'data_active': data_active, 'recon': recon,
                         'active': active, 'active_r': active_r}
    if 'w8' in only:
        data = load_vtu(VTU_DIR / 'w8_fopt_bubble_d6.vtu',
                        ['h_field', 's_field', 'wall_energy_density'])
        recon = reconstruct_grid(data, ['h_field', 's_field', 'wall_energy_density'],
                                 n_grid=n_grid, method='rbf', rbf_smoothing=5e-3,
                                 outside_mode='nearest', clip_to_data=True)
        bundles['w8'] = {'data': data, 'recon': recon}
    if 'qg2b' in only:
        data = load_vtu(VTU_DIR / 'qg2b_gw_wavepacket.vtu',
                        ['h_plus', 'h_cross', 'gw_energy_density'])
        recon = reconstruct_grid(data, ['h_plus', 'h_cross', 'gw_energy_density'],
                                 n_grid=n_grid, method='gauss', k=24, h=0.075,
                                 outside_mode='zero', mask_radius=data['radius'],
                                 clip_to_data=True)
        bundles['qg2b'] = {'data': data, 'recon': recon}
    return bundles


# ---------------------------------------------------------------------------
# Hero 02: c3 D6 3d orbital
# ---------------------------------------------------------------------------
def render_c3(bundle, theme_name, out_path, scale=1.0):
    data = bundle['data']
    recon = bundle['recon']
    grid = recon['grid']
    R = recon['radius']
    theme = THEMES[theme_name]
    cmaps = get_cmaps(theme_name)
    mode = data['fields']['d_wave_mode0']
    dens = data['fields']['d_wave_density']
    max_abs = max(abs(float(mode.min())), abs(float(mode.max())))
    dens_max = float(dens.max())
    lvl_solid = 0.38 * max_abs
    lvl_halo = 0.16 * max_abs
    z_floor = -R * 1.28
    pl = make_plotter(SIZE, theme, scale=scale)
    add_slice_plane(pl, recon, 'd_wave_density', z_floor, cmaps['energy'],
                    0.0, dens_max, alpha_max=theme['floor_alpha'], alpha_gamma=0.95,
                    alpha_start=0.0, signed=False, fade_radius=0.93, size_scale=1.0)
    add_slice_contours(pl, recon, 'd_wave_density', z_floor,
                       levels=[0.16 * dens_max, 0.38 * dens_max, 0.66 * dens_max],
                       color=theme['pos'], opacity=0.38, line_width=0.9, fade_radius=0.9)
    add_cage(pl, theme, radius=R * 1.16, center=(0.0, 0.0, 0.1), alpha_scale=0.9)
    add_lattice_edges(pl, theme, data['edges'], opacity=2.4, line_width=1.15)
    add_point_cloud(pl, theme, data['points'], point_size=6.0, opacity=0.95,
                    halo_scale=3.4)
    n_rec = recon['n']
    n_pts = len(data['points'])
    for sgn, color in ((1.0, theme['pos']), (-1.0, theme['neg'])):
        add_isosurface(pl, grid, 'd_wave_mode0', sgn * lvl_solid, color,
                       theme['orb_solid_alpha'], theme=theme)
        add_isosurface(pl, grid, 'd_wave_mode0', sgn * lvl_halo, color,
                       theme['orb_halo_alpha'], theme=theme)
    center = (0.0, 0.0, -0.55)
    cam = configure_camera(pl, center=center, radius=R, elev=22, azim=38,
                           parallel_scale_factor=1.64, up=(0.0, 0.0, 1.0))
    add_three_point_lights(pl, theme, center, R, cam)
    fg = capture_layer(pl, SIZE, scale)
    px_per_unit = (SIZE[1] * 0.5) / cam['parallel_scale']

    def hud(ax, W, H, th, dpi):
        draw_header(ax, W, H, th, dpi,
                    'E8 SIMULATOR · LAYER 1 · QUASICRYSTAL ORBITAL',
                    'D6 quasicrystal 3d orbital',
                    'Zero-splitting l = 2 orbital in the icosahedral D6 to H3 quasicrystal',
                    f'I_h splitting < 1e-12  ·  {n_pts} D6 vertices  ·  thin-plate RBF reconstruction {n_rec}^3')
        xbar = W - 262
        hud_colorbar(ax, xbar, 380, 16, 290, cmaps['c3_bipolar'], -max_abs, max_abs,
                     [-max_abs, 0.0, max_abs], 'd_wave_mode0 (signed)', th, dpi=dpi,
                     tick_fmt='{:.2f}')
        hud_text(ax, W - 92, 700, 'symmetric scale; solid +/-0.38 max, halo +/-0.16 max',
                 13.5, th['text_muted'], dpi=dpi, family='Menlo', alpha=0.72, ha='right')
        draw_nav(ax, W, H, th, dpi, cam, px_per_unit)
        draw_footer_notes(ax, W, H, th, dpi, [
            f'Source: results/vtu/c3.vtu ({n_pts} vertices, {data["mesh"].n_cells} cells) · projection: equatorial d_wave_density slice',
            f'VTU ranges: d_wave_mode0 [{fmt_val(mode.min())}, {fmt_val(mode.max())}]; d_wave_density [0, {fmt_val(dens_max)}]',
        ])
    return finalize_render(fg, SIZE, theme_name, hud, out_path)


# ---------------------------------------------------------------------------
# Hero 08: m2 SU(2) hedgehog monopole
# ---------------------------------------------------------------------------
def render_m2(bundle, theme_name, out_path, scale=1.0, cover_path=None):
    data = bundle['data']
    data_active = bundle['data_active']
    recon = bundle['recon']
    active = bundle['active']
    grid = recon['grid']
    theme = THEMES[theme_name]
    cmaps = get_cmaps(theme_name)
    h = data['fields']['higgs_norm']
    mag = data['fields']['mag_energy_density']
    mag_max = float(mag.max())
    h_max = float(h.max())
    active_pts = data['points'][active]
    ghost_pts = data['points'][~active]
    active_r = bundle['active_r']
    pl = make_plotter(SIZE, theme, scale=scale)
    add_cage(pl, theme, radius=5.85, center=(0.0, 0.0, 0.0), alpha_scale=0.95)
    if ghost_pts.size:
        add_point_cloud(pl, theme, ghost_pts, point_size=2.3, opacity=0.24,
                        color=theme['lattice_point'], halo=False, lighting=False)
    add_lattice_edges(pl, theme, data['edges'], opacity=2.0, line_width=1.0)
    add_point_cloud(pl, theme, active_pts, point_size=4.8, opacity=0.90,
                    halo_scale=3.2)
    higgs_cols = [to_hex(cmaps['higgs'](t)) for t in (0.35, 0.65, 0.9)]
    for lvl, op, col in ((0.50, 0.085, higgs_cols[0]),
                         (0.85, 0.085, higgs_cols[1]),
                         (0.92, 0.20, higgs_cols[2])):
        add_isosurface(pl, grid, 'higgs_norm', lvl * h_max, col, op,
                       theme=theme, cut_octant=4.3,
                       inner_only_radius=active_r - 0.12)
    domain_shell = pv.Sphere(radius=active_r + 0.02, theta_resolution=128,
                             phi_resolution=128).triangulate().clean()
    domain_shell = clip_octant(smooth_mesh(domain_shell), radius=active_r + 0.02)
    pl.add_mesh(domain_shell, color=theme['higgs'], opacity=0.075,
                smooth_shading=True, lighting=True, specular=0.5,
                specular_power=30, show_scalar_bar=False)
    sphere = pv.Sphere(radius=active_r + 0.04, theta_resolution=128, phi_resolution=128)
    cm_hex = [to_hex(cmaps['higgs'](t)) for t in np.linspace(0.0, 1.0, 64)]
    for normal, bounds in (('x', (-0.05, 0.05, 0.0, active_r, 0.0, active_r)),
                           ('y', (0.0, active_r, -0.05, 0.05, 0.0, active_r)),
                           ('z', (0.0, active_r, 0.0, active_r, -0.05, 0.05))):
        sl = grid.slice(normal=normal, origin=(0.0, 0.0, 0.0))
        sl = sl.clip_surface(sphere, invert=True)
        sl = sl.clip_box(bounds=bounds, invert=False)
        if sl.n_points:
            pl.add_mesh(sl, scalars='higgs_norm', cmap=cm_hex, clim=(0.0, h_max),
                        opacity=0.45, lighting=False, show_scalar_bar=False)
    op_m = opacity_curve([(0.0, 0.0), (0.03, 0.001), (0.10, 0.008), (0.25, 0.025),
                          (0.50, 0.030), (0.75, 0.055), (1.0, 0.090)], 128)
    add_volume_layer(pl, recon, 'mag_energy_density', cmaps['mag_core'],
                     (0.0, mag_max), op_m, cut_octant=True, shade=True,
                     blending='composite', ambient=0.20, diffuse=0.90, specular=0.15)
    add_isosurface(pl, grid, 'mag_energy_density', 0.62 * mag_max,
                   theme['core_light'], 0.20, theme=theme, cut_octant=5.85)
    add_hedgehog_arrows(pl, theme, data_active, radius_shell=active_r,
                        n_arrows=48, cut_octant=True, length_scale=0.85,
                        k=16, h=0.08, view_direction=camera_direction(21, 36))
    center = (0.0, 0.0, 0.25)
    cam = configure_camera(pl, center=center, radius=5.65, elev=21, azim=36,
                           parallel_scale_factor=1.32, up=(0.0, 0.0, 1.0))
    add_three_point_lights(pl, theme, center, 5.65, cam)
    fg = capture_layer(pl, SIZE, scale)
    px_per_unit = (SIZE[1] * 0.5) / cam['parallel_scale']

    def hud(ax, W, H, th, dpi):
        draw_header(ax, W, H, th, dpi,
                    'E8 SIMULATOR · LAYER 1 · TOPOLOGICAL SOLITON',
                    'SU(2) hedgehog monopole',
                    'Singularity-free non-Abelian monopole on the D6 quasicrystal',
                    f'higgs_norm: 0 to 1  ·  mag_energy_density peak {mag_max:.3f}  ·  active support r <= {active_r:.2f} a₀')
        xbar = W - 262
        hud_colorbar(ax, xbar, 350, 16, 220, cmaps['mag_core'], 0.0, mag_max,
                     [0.0, mag_max * 0.5, mag_max], 'mag_energy_density', th, dpi=dpi,
                     tick_fmt='{:.3f}')
        hud_colorbar(ax, xbar, 660, 16, 220, cmaps['higgs'], 0.0, h_max,
                     [0.0, 0.5, 1.0], 'higgs_norm', th, dpi=dpi, tick_fmt='{:.1f}')
        draw_nav(ax, W, H, th, dpi, cam, px_per_unit)
        draw_footer_notes(ax, W, H, th, dpi, [
            f'Source: results/vtu/m2_hedgehog.vtu ({len(data["points"])} vertices / {data["mesh"].n_cells} cells) · 3D thin-plate RBF reconstruction · 1/8 cutaway',
            f'Active field support: {int(active.sum())} / {len(data["points"])} vertices (r <= {active_r:.2f} a₀); remaining vertices zero-filled',
            'Hedgehog arrows: scalar-derived radial ansatz from higgs_norm; VTU has no vector field',
        ])
    out = finalize_render(fg, SIZE, theme_name, hud, out_path)
    if cover_path is not None:
        finalize_render(fg, SIZE, theme_name,
                        lambda ax, W, H, th, dpi: None, cover_path)
    return out


# ---------------------------------------------------------------------------
# Hero 12: w8 electroweak bubble
# ---------------------------------------------------------------------------
def render_w8(bundle, theme_name, out_path, scale=1.0):
    data = bundle['data']
    recon = bundle['recon']
    grid = recon['grid']
    R = recon['radius']
    theme = THEMES[theme_name]
    cmaps = get_cmaps(theme_name)
    hf = data['fields']['h_field']
    sf = data['fields']['s_field']
    wf = data['fields']['wall_energy_density']
    h_max = float(hf.max())
    s_max = float(sf.max())
    w_max = float(wf.max())
    z_floor = -R * 1.08
    is_light = theme_name == 'light'
    floor_alpha = 0.80 if is_light else 0.50
    contour_opacity = 0.65 if is_light else 0.40
    pl = make_plotter(SIZE, theme, scale=scale)
    add_slice_plane(pl, recon, 'wall_energy_density', z_floor, cmaps['energy'],
                   0.0, w_max, alpha_max=floor_alpha, alpha_gamma=0.9, alpha_start=0.0,
                    signed=False, fade_radius=0.9, size_scale=1.0)
    add_slice_contours(pl, recon, 'wall_energy_density', z_floor,
                       levels=[0.18 * w_max, 0.38 * w_max, 0.62 * w_max, 0.82 * w_max],
                       color=theme['wall_light'], opacity=contour_opacity, line_width=1.0,
                       fade_radius=0.88)
    add_cage(pl, theme, radius=6.25, center=(0.0, 0.0, 0.0), alpha_scale=0.85)
    add_point_cloud(pl, theme, data['points'], point_size=3.0, opacity=0.45,
                    halo=True, halo_scale=2.4, lighting=False)
    if is_light:
        s_cols = ['#5B21B6', '#6D28D9']
        s_ops = (0.10, 0.08)
        wall_cols = ['#C2410C', '#D97706']
        wall_ops = (0.38, 0.34)
        h_cols = ['#063B58', '#0B7FA8']
        h_ops = (0.32, 0.36)
        vol_scale = 0.75
    else:
        s_cols = [to_hex(cmaps['s_haze'](t)) for t in (0.55, 0.85)]
        s_ops = (0.05, 0.04)
        wall_cols = [theme['wall_mid'], theme['wall_light']]
        wall_ops = (0.26, 0.40)
        h_cols = [to_hex(cmaps['h_core'](t)) for t in (0.25, 0.55)]
        h_ops = (0.26, 0.30)
        vol_scale = 1.0
    for level, op, col in ((0.88 * s_max, s_ops[0], s_cols[0]),
                           (0.95 * s_max, s_ops[1], s_cols[1])):
        add_isosurface(pl, grid, 's_field', level, col, op,
                       theme=theme, cut_octant=6.5)
    for level, op, col in ((0.42 * w_max, wall_ops[0], wall_cols[0]),
                           (0.68 * w_max, wall_ops[1], wall_cols[1])):
        add_isosurface(pl, grid, 'wall_energy_density', level, col, op,
                       theme=theme, cut_octant=6.5)
    for level, op, col in ((0.85 * h_max, h_ops[0], h_cols[0]),
                           (0.95 * h_max, h_ops[1], h_cols[1])):
        add_isosurface(pl, grid, 'h_field', level, col, op,
                       theme=theme, cut_octant=6.5)
    op_h = opacity_curve([(0.0, 0.0), (0.15, 0.001), (0.35, 0.004), (0.55, 0.010),
                          (0.75, 0.018), (0.90, 0.028), (1.0, 0.038)], 128)
    op_h = op_h * vol_scale
    add_volume_layer(pl, recon, 'h_field', cmaps['h_core'], (0.0, h_max),
                     op_h, cut_octant=True, shade=True, blending='composite',
                     ambient=0.20, diffuse=0.80, specular=0.05)
    center = (0.0, 0.0, -1.10)
    cam = configure_camera(pl, center=center, radius=6.45, elev=24, azim=35,
                           parallel_scale_factor=1.54, up=(0.0, 0.0, 1.0))
    add_three_point_lights(pl, theme, center, 6.45, cam)
    fg = capture_layer(pl, SIZE, scale)
    px_per_unit = (SIZE[1] * 0.5) / cam['parallel_scale']

    def hud(ax, W, H, th, dpi):
        draw_header(ax, W, H, th, dpi,
                    'E8 SIMULATOR · LAYER 1 · ELECTROWEAK FOPT',
                    'Constrained 3D electroweak bubble',
                    'Two-field (h, s) true-vacuum bubble in the D6 false vacuum',
                    'Constrained 3D Bubble · mu_Q = -0.1559 · 62-dir cv_all = 7.76% vs Z³ 7.94% · 12-dir I_h orbit < 1e-12')
        xbar = W - 262
        hud_colorbar(ax, xbar, 360, 16, 250, cmaps['energy'], 0.0, w_max,
                     [0.0, w_max * 0.5, w_max], 'wall_energy_density', th, dpi=dpi,
                     tick_fmt='{:.1f}')
        draw_legend_item(ax, W - 430, 686, th['h_core'], 'h_field (true vacuum)', th, dpi)
        draw_legend_item(ax, W - 430, 718, th['s_haze'], 's_field (false vacuum haze)', th, dpi)
        draw_nav(ax, W, H, th, dpi, cam, px_per_unit)
        draw_footer_notes(ax, W, H, th, dpi, [
            f'Source: results/vtu/w8_fopt_bubble_d6.vtu ({len(data["points"])} vertices / {data["mesh"].n_cells} cells) · 1/8 octant cutaway',
            f'Fields read from VTU: h_field, s_field, wall_energy_density · global RBF reconstruction {recon["n"]}^3 · floor: equatorial wall slice',
        ])
    return finalize_render(fg, SIZE, theme_name, hud, out_path)


# ---------------------------------------------------------------------------
# Hero 10: qg2b spin-2 gravitational wave packet diptych
# ---------------------------------------------------------------------------
PANEL_W, PANEL_H = 1092, 1360
PANEL_LEFT = (80, 230)
PANEL_RIGHT = (1228, 230)
QG_CENTER = (0.0, 0.0, -2.4)
QG_ELEV = 34.0
QG_AZIM = -55.0
QG_SCALE_FACTOR = 1.12


def configure_qg_camera(pl, R):
    return configure_camera(pl, center=QG_CENTER, radius=R, elev=QG_ELEV,
                            azim=QG_AZIM, parallel_scale_factor=QG_SCALE_FACTOR,
                            up=(0.0, 0.0, 1.0))


def add_qg_shell_points(pl, data, R, theme):
    r_pts = np.linalg.norm(data['points'], axis=1)
    shell_pts = data['points'][r_pts > 0.72 * R]
    if shell_pts.size:
        add_point_cloud(pl, theme, shell_pts, point_size=1.8, opacity=0.20,
                        halo=False, lighting=False)


def render_qg_strain_panel(bundle, theme_name, scale=1.0):
    data = bundle['data']
    recon = bundle['recon']
    grid = recon['grid']
    R = recon['radius']
    theme = THEMES[theme_name]
    src = data['fields']['h_plus']
    max_abs = max(abs(float(src.min())), abs(float(src.max())))
    solid = 0.30 * max_abs
    halo = 0.20 * max_abs
    panelsize = (PANEL_W, PANEL_H)
    pl = make_plotter(panelsize, theme, scale=scale)
    add_qg_shell_points(pl, data, R, theme)
    for sgn, color in ((1.0, theme['qg_pos']), (-1.0, theme['qg_neg'])):
        add_isosurface(pl, grid, 'h_plus', sgn * solid, color, 0.88, theme=theme)
        add_isosurface(pl, grid, 'h_plus', sgn * halo, color, 0.15, theme=theme)
    z_ring = -R * 1.10
    add_ring_pair(pl, theme, 4.0, z_ring, amp=0.18, angle=0.0,
                  tube_scale=0.55, show_arc=False)
    cam = configure_qg_camera(pl, R)
    add_three_point_lights(pl, theme, QG_CENTER, R * 0.8, cam)
    fg = capture_layer(pl, panelsize, scale)
    return fg, cam


def render_qg_energy_panel(bundle, theme_name, scale=1.0):
    data = bundle['data']
    recon = bundle['recon']
    grid = recon['grid']
    R = recon['radius']
    theme = THEMES[theme_name]
    cmaps = get_cmaps(theme_name)
    src = data['fields']['gw_energy_density']
    emax = float(src.max())
    panelsize = (PANEL_W, PANEL_H)
    is_light = theme_name == 'light'
    z_floor = -R * 1.10
    pl = make_plotter(panelsize, theme, scale=scale)
    add_qg_shell_points(pl, data, R, theme)
    add_slice_plane(pl, recon, 'gw_energy_density', z_floor, cmaps['energy'],
                    0.0, emax, alpha_max=0.95 if is_light else 0.98,
                    alpha_gamma=0.85, alpha_start=0.0, signed=False,
                    fade_radius=0.66, size_scale=1.0)
    add_slice_contours(pl, recon, 'gw_energy_density', z_floor,
                       levels=[0.08 * emax, 0.20 * emax, 0.36 * emax],
                       color=theme['wall_light'],
                       opacity=0.85 if is_light else 0.90,
                       line_width=1.45, fade_radius=0.64)
    e_cols = [to_hex(cmaps['energy'](t)) for t in (0.62, 0.86)]
    for lvl, op, col in ((0.18 * emax, 0.34, e_cols[0]),
                         (0.42 * emax, 0.55, e_cols[1])):
        add_isosurface(pl, grid, 'gw_energy_density', lvl, col, op,
                       theme=theme, cut_octant=R)
    cam = configure_qg_camera(pl, R)
    add_three_point_lights(pl, theme, QG_CENTER, R * 0.8, cam)
    fg = capture_layer(pl, panelsize, scale)
    return fg, cam


def render_qg2b(bundle, theme_name, out_path, scale=1.0):
    data = bundle['data']
    recon = bundle['recon']
    theme = THEMES[theme_name]
    cmaps = get_cmaps(theme_name)
    fg_left, cam = render_qg_strain_panel(bundle, theme_name, scale)
    fg_right, _ = render_qg_energy_panel(bundle, theme_name, scale)
    canvas = Image.new('RGBA', SIZE, (0, 0, 0, 0))
    canvas.alpha_composite(Image.fromarray(fg_left), PANEL_LEFT)
    canvas.alpha_composite(Image.fromarray(fg_right), PANEL_RIGHT)
    fg_full = np.asarray(canvas)
    plus = data['fields']['h_plus']
    cross = data['fields']['h_cross']
    energy = data['fields']['gw_energy_density']
    plus_max = max(abs(float(plus.min())), abs(float(plus.max())))
    cross_max = max(abs(float(cross.min())), abs(float(cross.max())))
    energy_max = float(energy.max())
    leak_pct = 100.0 * cross_max / plus_max
    px_per_unit = (PANEL_H * 0.5) / cam['parallel_scale']
    divider_x = (PANEL_LEFT[0] + PANEL_W + PANEL_RIGHT[0]) / 2.0
    n_pts = len(data['points'])
    n_cells = data['mesh'].n_cells
    n_rec = recon['n']

    def hud(ax, W, H, th, dpi):
        draw_header(ax, W, H, th, dpi,
                    'E8 SIMULATOR · LAYER 1 · SPIN-2 GRAVITON',
                    'Spin-2 gravitational wave packet',
                    f'Pure h+ quadrupole launch in D6 · cross-polarization leakage max|h×|/max|h+| = {leak_pct:.2f}% ({cross_max:.5f} / {plus_max:.4f})',
                    f'max |h+| = {plus_max:.4f}  ·  max gw_energy_density = {energy_max:.4g}  ·  identical camera  ·  test-mass ring schematic',
                    title_size=44)
        ax.plot([divider_x, divider_x], [246, 1570], color=th['line'], lw=0.8,
                alpha=0.28, zorder=8)
        hud_text(ax, PANEL_LEFT[0] + 36, PANEL_LEFT[1] + 24,
                 'h+ · primary quadrupole strain', 30, th['text'], dpi=dpi, weight='bold')
        hud_text(ax, PANEL_LEFT[0] + 36, PANEL_LEFT[1] + 66,
                 f'max |h+| = {plus_max:.4f} · symmetric scale', 15,
                 th['text_muted'], dpi=dpi, family='Menlo', alpha=0.88)
        hud_text(ax, PANEL_RIGHT[0] + 36, PANEL_RIGHT[1] + 24,
                 'GW energy density', 30, th['text'], dpi=dpi, weight='bold')
        hud_text(ax, PANEL_RIGHT[0] + 36, PANEL_RIGHT[1] + 66,
                 f'max = {energy_max:.4g} · inferno isosurfaces + 1/8 cut + equatorial slice',
                 15, th['text_muted'], dpi=dpi, family='Menlo', alpha=0.88)
        xbar_l = PANEL_LEFT[0] + PANEL_W - 180
        hud_colorbar(ax, xbar_l, PANEL_LEFT[1] + 120, 12, 140,
                     cmaps['qg_bipolar'], -1.0, 1.0, [-1.0, 0.0, 1.0],
                     'h+ / max|h+|', th, dpi=dpi, tick_fmt='{:.0f}')
        xbar_r = PANEL_RIGHT[0] + PANEL_W - 185
        hud_colorbar(ax, xbar_r, PANEL_RIGHT[1] + 120, 12, 140,
                     cmaps['energy'], 0.0, energy_max,
                     [0.0, energy_max * 0.5, energy_max], 'gw energy density',
                     th, dpi=dpi, tick_fmt='{:.3f}')
        hud_trihedron(ax, 118, H - 132, 46, cam, th, dpi=dpi)
        length_world, length_px = pick_scale_length(px_per_unit, target_px=150.0)
        hud_scale_bar(ax, 248, H - 96, length_px, f'{length_world:g} a₀', th, dpi=dpi)
        draw_footer_notes(ax, W, H, th, dpi, [
            f'Source: results/vtu/qg2b_gw_wavepacket.vtu ({n_pts} vertices / {n_cells} cells) · Gaussian-kernel reconstruction {n_rec}^3',
            f'Pure h+ quadrupole launch · cross-polarization leakage max|h×|/max|h+| = {leak_pct:.2f}% ({cross_max:.5f} / {plus_max:.4f})',
            'Left: h+ test-mass ring schematic (strain exaggerated) · right: gw_energy_density inferno isosurfaces + 1/8 cut + equatorial slice',
        ])
    return finalize_render(fg_full, SIZE, theme_name, hud, out_path)

HEROES = {
    'c3': ('fig3d_02_d6_3d_orbital.png', render_c3),
    'm2': ('fig3d_08_su2_hedgehog_monopole.png', render_m2),
    'qg2b': ('fig3d_10_spin2_gw_wavepacket.png', render_qg2b),
    'w8': ('fig3d_12_electroweak_bubble_d6.png', render_w8),
}


def main():
    ap = argparse.ArgumentParser(description='Render Phase V1 showcase heroes')
    ap.add_argument('--only', default='', help='comma list: c3,m2,qg2b,w8')
    ap.add_argument('--theme', default='both', choices=['both', 'dark', 'light'])
    ap.add_argument('--scale', type=float, default=1.0, help='render supersampling factor')
    ap.add_argument('--n-grid', type=int, default=112)
    ap.add_argument('--single', default='', help='debug single hero, skip others')
    ap.add_argument('--book-plate', action='store_true',
                    help='write clean book plates to docs/assets/showcase/book (light theme)')
    args = ap.parse_args()
    only = [s.strip() for s in args.only.split(',') if s.strip()] or None
    if args.single:
        only = [args.single]
    global BOOK_PLATE
    BOOK_PLATE = args.book_plate
    themes = ['light'] if args.book_plate else (['dark', 'light'] if args.theme == 'both' else [args.theme])
    t0 = time.time()
    bundles = build_bundles(only=only, n_grid=args.n_grid)
    print('reconstruction done in {:.1f}s'.format(time.time() - t0), flush=True)
    outputs = []
    for key, bundle in bundles.items():
        if key not in HEROES:
            continue
        filename, func = HEROES[key]
        for theme_name in themes:
            out_path = OUT_ROOT / ('book' if args.book_plate else theme_name) / filename
            t1 = time.time()
            if args.book_plate and key == 'm2':
                cover_path = OUT_ROOT / 'book' / 'cover_monopole_plate.png'
                func(bundle, theme_name, out_path, scale=args.scale, cover_path=cover_path)
                crop_book_plate(out_path)
                crop_cover_plate(cover_path)
                outputs.extend([out_path, cover_path])
            else:
                func(bundle, theme_name, out_path, scale=args.scale)
                if args.book_plate:
                    crop_book_plate(out_path)
                outputs.append(out_path)
            print('wrote {} ({:.1f}s)'.format(out_path, time.time() - t1), flush=True)
    print('all done in {:.1f}s'.format(time.time() - t0), flush=True)


if __name__ == '__main__':
    main()
