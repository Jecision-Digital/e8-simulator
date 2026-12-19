# Phase V2 gallery renders: remaining nine 3D showcase assets (dark/light).
# Reads results/vtu/*.vtu only; never modifies source data.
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
from matplotlib.colors import to_hex
from matplotlib.patches import Rectangle

sys.path.insert(0, str(Path(__file__).resolve().parent))
from vtu_engine import *
import vtu_engine as eng
import render_phase1_heroes as ph1

ROOT = Path(__file__).resolve().parents[2]
VTU_DIR = ROOT / 'results' / 'vtu'
OUT_ROOT = ROOT / 'docs' / 'assets' / 'showcase'
SIZE = (2400, 1800)


def check_top(fg_rgba, label, limit=245):
    top = foreground_top_y(fg_rgba)
    if top is None:
        print('[WARN] {}: foreground empty'.format(label), flush=True)
    elif top < limit:
        print('[WARN] {}: 3D top y={} < {}'.format(label, top, limit), flush=True)
    else:
        print('[OK] {}: 3D top y={}'.format(label, top), flush=True)
    return top


def add_scalar_spheres(pl, points, values, field, cmap, vmin, vmax,
                       base_radius=0.07, rmin=0.75, rmax=1.25, opacity=1.0):
    points = np.asarray(points, dtype=np.float64)
    values = np.asarray(values, dtype=np.float64)
    vnorm = np.clip((values - vmin) / max(vmax - vmin, 1e-12), 0.0, 1.0)
    radii = base_radius * (rmin + (rmax - rmin) * vnorm)
    base = pv.Sphere(radius=1.0, theta_resolution=8, phi_resolution=8).triangulate()
    bp = np.asarray(base.points, dtype=np.float64)
    tri = np.asarray(base.faces).reshape(-1, 4)[:, 1:]
    n_base = len(bp)
    n_tri = len(tri)
    all_pts = []
    all_faces = []
    all_scalars = []
    for idx, (p, v, r) in enumerate(zip(points, values, radii)):
        all_pts.append(bp * r + p)
        tri_i = tri + idx * n_base
        faces_i = np.column_stack([np.full(n_tri, 3, dtype=np.int64), tri_i])
        all_faces.append(faces_i)
        all_scalars.append(np.full(n_base, v, dtype=np.float64))
    pts_all = np.vstack(all_pts)
    faces_all = np.vstack(all_faces).ravel().astype(np.int64)
    poly = pv.PolyData(pts_all, faces=faces_all)
    poly.point_data[field] = np.concatenate(all_scalars)
    pl.add_mesh(poly, scalars=field, cmap=eng._cmap_colors(cmap), clim=(vmin, vmax),
                opacity=opacity, smooth_shading=True, lighting=True,
                specular=0.65, specular_power=30, show_scalar_bar=False)
    return poly


def add_dashed_sphere(pl, radius, color, opacity=0.35, line_width=0.9,
                      n_lat=7, n_lon=8, center=(0.0, 0.0, 0.0), n_seg=64):
    cx, cy, cz = center
    segs = []
    theta = np.linspace(0.0, 2.0 * np.pi, n_seg + 1)
    for zfrac in np.linspace(-0.72, 0.72, n_lat):
        z = radius * zfrac
        rr = np.sqrt(max(radius * radius - z * z, 0.0))
        for i in range(0, n_seg, 2):
            a0, a1 = theta[i], theta[i + 1]
            p0 = np.array([cx + rr * np.cos(a0), cy + rr * np.sin(a0), cz + z])
            p1 = np.array([cx + rr * np.cos(a1), cy + rr * np.sin(a1), cz + z])
            segs.append((p0, p1))
    for k in range(n_lon):
        phi = np.pi * k / n_lon
        for i in range(0, n_seg, 2):
            t0, t1 = theta[i] - np.pi / 2.0, theta[i + 1] - np.pi / 2.0
            p0 = np.array([cx + radius * np.cos(t0) * np.cos(phi),
                           cy + radius * np.cos(t0) * np.sin(phi),
                           cz + radius * np.sin(t0)])
            p1 = np.array([cx + radius * np.cos(t1) * np.cos(phi),
                           cy + radius * np.cos(t1) * np.sin(phi),
                           cz + radius * np.sin(t1)])
            segs.append((p0, p1))
    pts = []
    lines = []
    off = 0
    for p0, p1 in segs:
        pts.append(np.vstack([p0, p1]))
        lines.append(np.array([2, off, off + 1]))
        off += 2
    pts = np.vstack(pts)
    lines = np.concatenate(lines).astype(np.int64)
    poly = pv.PolyData(pts, lines=lines)
    pl.add_mesh(poly, color=color, opacity=opacity, line_width=line_width,
                show_scalar_bar=False)
    return poly


def add_arrow_glyph(pl, start, direction, scale, color, opacity=0.9):
    arrow = pv.Arrow(start=start, direction=direction, scale=scale, tip_length=0.28,
                     tip_radius=0.09, shaft_radius=0.024, tip_resolution=12,
                     shaft_resolution=10)
    pl.add_mesh(arrow, color=color, opacity=opacity, smooth_shading=True,
                lighting=True, specular=0.8, specular_power=30, show_scalar_bar=False)


def draw_top_header(ax, W, H, theme, dpi, kicker, title, subtitle, invariant, title_size=46):
    ph1.draw_header(ax, W, H, theme, dpi, kicker, title, subtitle, invariant,
                    title_size=title_size)


def build_bundles(only=None, n_grid=112):
    only = set(only) if only else {'c2', 'g2', 'g3', 'h1a', 'h1b', 'm1', 'qg2a', 's1', 'scatter'}
    bundles = {}
    if 'c2' in only:
        data = load_vtu(VTU_DIR / 'c2.vtu', ['star0'])
        bundles['c2'] = {'data': data}
    if 'g2' in only:
        data = load_vtu(VTU_DIR / 'g2.vtu', ['d_wave_mode0', 'd_wave_density'])
        recon = reconstruct_grid(data, ['d_wave_mode0', 'd_wave_density'],
                                 n_grid=n_grid, method='rbf', rbf_smoothing=1e-6,
                                 mask_radius=data['radius'], outside_mode='zero',
                                 clip_to_data=True)
        bundles['g2'] = {'data': data, 'recon': recon}
    if 'g3' in only:
        data = load_vtu(VTU_DIR / 'g3.vtu', ['prob_density', 'grav_potential', 'adm_psi_c'])
        recon = reconstruct_grid(data, ['prob_density', 'grav_potential', 'adm_psi_c'],
                                 n_grid=n_grid, method='gauss', k=24, h=0.065,
                                 outside_mode='nearest', clip_to_data=True)
        bundles['g3'] = {'data': data, 'recon': recon}
    if 'h1a' in only:
        data = load_vtu(VTU_DIR / 'h1a_star.vtu', ['prob_density', 'adm_psi_c'])
        recon = reconstruct_grid(data, ['prob_density', 'adm_psi_c'],
                                 n_grid=n_grid, method='gauss', k=24, h=0.065,
                                 outside_mode='nearest', clip_to_data=True)
        bundles['h1a'] = {'data': data, 'recon': recon}
    if 'h1b' in only:
        data = load_vtu(VTU_DIR / 'h1b_higgs_core.vtu',
                        ['higgs_vev', 'ricci_r3', 'adm_psi_c'])
        recon = reconstruct_grid(data, ['higgs_vev', 'ricci_r3', 'adm_psi_c'],
                                 n_grid=n_grid, method='rbf', rbf_smoothing=3e-3,
                                 mask_radius=data['radius'], outside_mode='zero',
                                 clip_to_data=True)
        bundles['h1b'] = {'data': data, 'recon': recon}
    if 'm1' in only:
        data = load_vtu(VTU_DIR / 'm1.vtu', ['monopole_gs_density'])
        recon = reconstruct_grid(data, ['monopole_gs_density'],
                                 n_grid=n_grid, method='rbf', rbf_smoothing=1e-6,
                                 mask_radius=data['radius'], outside_mode='zero',
                                 clip_to_data=True)
        bundles['m1'] = {'data': data, 'recon': recon}
    if 'qg2a' in only:
        data = load_vtu(VTU_DIR / 'qg2a_bmv_setup.vtu',
                        ['rho_superpos', 'grav_potential_diff'])
        recon = reconstruct_grid(data, ['rho_superpos', 'grav_potential_diff'],
                                 n_grid=n_grid, method='gauss', k=24, h=0.06,
                                 outside_mode='nearest', clip_to_data=True)
        bundles['qg2a'] = {'data': data, 'recon': recon}
    if 's1' in only:
        data = load_vtu(VTU_DIR / 's1_lightcone_t32.vtu', ['prob_density', 'psi_real'])
        recon = reconstruct_grid(data, ['prob_density', 'psi_real'],
                                 n_grid=n_grid, method='gauss', k=24, h=0.06,
                                 outside_mode='nearest', clip_to_data=True)
        bundles['s1'] = {'data': data, 'recon': recon}
    if 'scatter' in only:
        frames = []
        for i in range(5):
            fp = VTU_DIR / 'm1_scatter_f{:02d}.vtu'.format(i)
            d = load_vtu(fp, ['prob_density', 'psi_real'])
            rec = reconstruct_grid(d, ['prob_density', 'psi_real'],
                                   n_grid=64, method='gauss', k=24, h=0.075,
                                   box_radius=6.15, mask_radius=d['radius'],
                                   outside_mode='zero', clip_to_data=True)
            frames.append({'data': d, 'recon': rec})
        bundles['scatter'] = {'frames': frames}
    return bundles

def draw_histogram_hud(ax, values, x0, y0, w, h, cmap, theme, dpi, title, bins=16):
    values = np.asarray(values, dtype=np.float64)
    counts, edges = np.histogram(values, bins=bins)
    counts = counts.astype(np.float64)
    cmax = max(float(counts.max()), 1.0)
    ax.plot([x0, x0 + w], [y0 + h, y0 + h], color=theme['line'], lw=0.8,
            alpha=0.55, zorder=9)
    for i in range(bins):
        frac = counts[i] / cmax
        bw = (w / bins) * 0.80
        bx = x0 + (i + 0.10) * (w / bins)
        bh = frac * h
        col = to_hex(cmap((i + 0.5) / bins))
        ax.add_patch(Rectangle((bx, y0 + h - bh), bw, bh, facecolor=col,
                               edgecolor='none', alpha=0.92, zorder=10))
    hud_text(ax, x0, y0 - 28, title, 15, theme['text_muted'], dpi=dpi,
             family='Menlo', alpha=0.92)
    hud_text(ax, x0, y0 + h + 13, '{:.2f}'.format(float(values.min())), 12.5,
             theme['text_muted'], dpi=dpi, family='Menlo', alpha=0.85)
    hud_text(ax, x0 + w / 2.0, y0 + h + 13, 'mean {:.2f}'.format(float(values.mean())),
             12.5, theme['text_muted'], dpi=dpi, family='Menlo', ha='center', alpha=0.85)
    hud_text(ax, x0 + w, y0 + h + 13, '{:.2f}'.format(float(values.max())), 12.5,
             theme['text_muted'], dpi=dpi, family='Menlo', ha='right', alpha=0.85)


def render_c2(bundle, theme_name, out_path, scale=1.0):
    data = bundle['data']
    mesh = data['mesh']
    points = data['points']
    star0 = np.asarray(mesh['star0'], dtype=np.float64)
    R = data['radius']
    theme = THEMES[theme_name]
    cmaps = get_cmaps(theme_name)
    star_min, star_max = float(star0.min()), float(star0.max())
    pl = make_plotter(SIZE, theme, scale=scale)
    add_cage(pl, theme, radius=R * 1.18, center=(0.0, 0.0, 0.0), alpha_scale=0.9)
    edges = clip_octant(data['edges'], center=(0.0, 0.0, 0.0), radius=R * 1.03)
    add_lattice_edges(pl, theme, edges, opacity=4.5, line_width=1.25)
    cut = (points[:, 0] > 0) & (points[:, 1] > 0) & (points[:, 2] > 0)
    pts = points[~cut]
    vals = star0[~cut]
    add_scalar_spheres(pl, pts, vals, 'star0', cmaps['viridis'], star_min, star_max,
                       base_radius=0.075, rmin=0.70, rmax=1.30)
    center = (0.0, 0.0, 0.18)
    cam = configure_camera(pl, center=center, radius=R, elev=22, azim=38,
                           parallel_scale_factor=1.54, up=(0.0, 0.0, 1.0))
    add_three_point_lights(pl, theme, center, R, cam)
    fg = capture_layer(pl, SIZE, scale)
    check_top(fg, 'c2')
    px_per_unit = (SIZE[1] * 0.5) / cam['parallel_scale']
    n_pts = len(points)
    n_cells = mesh.n_cells
    n_rec = 0

    def hud(ax, W, H, th, dpi):
        draw_top_header(ax, W, H, th, dpi,
                        'E8 SIMULATOR · LAYER 1 · QUASICRYSTAL LATTICE',
                        'D6 to H3 quasicrystal lattice',
                        'Cut-and-project D6 lattice on the icosahedral H3 quasicrystal',
                        f'{n_pts} lattice vertices · {n_cells} DEC graph edges · 1/8 octant cutaway')
        xbar = W - 262
        hud_colorbar(ax, xbar, 360, 16, 220, cmaps['viridis'], star_min, star_max,
                     [star_min, 0.5 * (star_min + star_max), star_max],
                     'star0 (Voronoi volume)', th, dpi=dpi, tick_fmt='{:.2f}')
        draw_histogram_hud(ax, star0, W - 360, 690, 240, 140, cmaps['viridis'], th,
                           dpi, 'star0 distribution ({} vertices)'.format(n_pts))
        ph1.draw_nav(ax, W, H, th, dpi, cam, px_per_unit)
        ph1.draw_footer_notes(ax, W, H, th, dpi, [
            f'Source: results/vtu/c2.vtu ({n_pts} vertices / {n_cells} DEC graph edges) · geometry-only export (star0, r_par, window_weight)',
            'star0 = Voronoi dual-cell volume V_u · spheres colored and scaled by star0 · 1/8 octant cutaway',
        ])
    return finalize_render(fg, SIZE, theme_name, hud, out_path)


def render_g2(bundle, theme_name, out_path, scale=1.0):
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
    z_floor = -R * 1.24
    pl = make_plotter(SIZE, theme, scale=scale)
    add_slice_plane(pl, recon, 'd_wave_density', z_floor, cmaps['energy'],
                    0.0, dens_max, alpha_max=theme['floor_alpha'], alpha_gamma=0.95,
                    alpha_start=0.0, signed=False, fade_radius=0.93, size_scale=1.0)
    add_slice_contours(pl, recon, 'd_wave_density', z_floor,
                       levels=[0.16 * dens_max, 0.38 * dens_max, 0.66 * dens_max],
                       color=theme['pos'], opacity=0.38, line_width=0.9, fade_radius=0.9)
    add_cage(pl, theme, radius=R * 1.05, center=(0.0, 0.0, 0.0), alpha_scale=0.85)
    add_lattice_edges(pl, theme, data['edges'], opacity=1.6, line_width=0.85)
    add_point_cloud(pl, theme, data['points'], point_size=4.2, opacity=0.85,
                    halo_scale=3.0)
    for sgn, color in ((1.0, theme['pos']), (-1.0, theme['neg'])):
        add_isosurface(pl, grid, 'd_wave_mode0', sgn * lvl_solid, color,
                       theme['orb_solid_alpha'], theme=theme)
        add_isosurface(pl, grid, 'd_wave_mode0', sgn * lvl_halo, color,
                       theme['orb_halo_alpha'], theme=theme)
    r_pts = np.linalg.norm(data['points'], axis=1)
    lobe_mask = np.abs(mode) > lvl_solid
    lobe_r = float(r_pts[lobe_mask].max()) if lobe_mask.any() else 0.7 * R
    ref_r = min(R * 0.92, lobe_r * 1.12)
    add_dashed_sphere(pl, ref_r, theme['text_muted'], opacity=0.42, line_width=0.90)
    stretch_color = '#34D399' if theme_name == 'dark' else '#059669'
    compress_color = '#FF6B6B' if theme_name == 'dark' else '#DC2626'
    add_arrow_glyph(pl, (1.22 * ref_r, 0.0, 0.0), (1.0, 0.0, 0.0), 0.45 * ref_r,
                    stretch_color, opacity=0.92)
    add_arrow_glyph(pl, (-1.22 * ref_r, 0.0, 0.0), (-1.0, 0.0, 0.0), 0.45 * ref_r,
                    stretch_color, opacity=0.92)
    add_arrow_glyph(pl, (0.0, 1.68 * ref_r, 0.0), (0.0, -1.0, 0.0), 0.45 * ref_r,
                    compress_color, opacity=0.92)
    add_arrow_glyph(pl, (0.0, -1.68 * ref_r, 0.0), (0.0, 1.0, 0.0), 0.45 * ref_r,
                    compress_color, opacity=0.92)
    center = (0.0, 0.0, -0.15)
    cam = configure_camera(pl, center=center, radius=R, elev=22, azim=38,
                           parallel_scale_factor=1.45, up=(0.0, 0.0, 1.0))
    add_three_point_lights(pl, theme, center, R, cam)
    fg = capture_layer(pl, SIZE, scale)
    check_top(fg, 'g2')
    px_per_unit = (SIZE[1] * 0.5) / cam['parallel_scale']
    n_pts = len(data['points'])
    n_rec = recon['n']

    def hud(ax, W, H, th, dpi):
        draw_top_header(ax, W, H, th, dpi,
                        'E8 SIMULATOR · LAYER 1 · TIDAL STRAIN',
                        'Weak tidal strain on the 3d orbital',
                        'SPD tidal strain S = diag(1+eps, 1-eps, ...) on the D6 quasicrystal',
                        f'd_wave_mode0: {mode.min():.4f} to {mode.max():.4f}  ·  {n_pts} vertices  ·  thin-plate RBF reconstruction {n_rec}^3')
        xbar = W - 262
        hud_colorbar(ax, xbar, 380, 16, 290, cmaps['c3_bipolar'], -max_abs, max_abs,
                     [-max_abs, 0.0, max_abs], 'd_wave_mode0 (signed)', th, dpi=dpi,
                     tick_fmt='{:.2f}')
        ph1.draw_legend_item(ax, W - 420, 760, stretch_color,
                             'stretch axis +/-x (schematic)', th, dpi)
        ph1.draw_legend_item(ax, W - 420, 792, compress_color,
                             'compress axis +/-y (schematic)', th, dpi)
        hud_text(ax, W - 92, 840, f'reference sphere r = {ref_r:.2f} a₀ (dashed)',
                 13.5, th['text_muted'], dpi=dpi, family='Menlo', alpha=0.75, ha='right')
        ph1.draw_nav(ax, W, H, th, dpi, cam, px_per_unit)
        ph1.draw_footer_notes(ax, W, H, th, dpi, [
            f'Source: results/vtu/g2.vtu ({n_pts} vertices / {data["mesh"].n_cells} cells) · icosahedral cage · floor: equatorial d_wave_density slice',
            'Dashed sphere and tidal axis arrows are schematic; isosurface levels +/-0.38 and +/-0.16 max|d_wave_mode0|',
        ])
    return finalize_render(fg, SIZE, theme_name, hud, out_path)


def render_g3(bundle, theme_name, out_path, scale=1.0):
    data = bundle['data']
    recon = bundle['recon']
    grid = recon['grid']
    R = recon['radius']
    theme = THEMES[theme_name]
    cmaps = get_cmaps(theme_name)
    prob = data['fields']['prob_density']
    grav = data['fields']['grav_potential']
    prob_max = float(prob.max())
    grav_min, grav_max = float(grav.min()), float(grav.max())
    pl = make_plotter(SIZE, theme, scale=scale)
    z_base = -5.6
    warp_depth = 2.8
    disk_radius = 6.4
    well_cmap = cmaps['well'].reversed()
    add_warped_metric_floor(pl, recon, 'grav_potential', z_base, warp_depth,
                            well_cmap, grav_min, grav_max, deeper='low',
                            disk_radius=disk_radius,
                            grid_color='#DCEBFA' if theme_name == 'dark' else '#1E3A5F',
                            grid_opacity=0.40, n_spokes=12, n_rings=6, smooth_sigma=1.8,
                            contour_levels=np.linspace(grav_min + 0.08 * (grav_max - grav_min),
                                                       grav_max - 0.08 * (grav_max - grav_min), 5),
                            contour_color='#BDE8FF' if theme_name == 'dark' else '#1E3A5F',
                            contour_opacity=0.45, contour_width=1.0, alpha=0.92)
    op_p = ph1.opacity_curve([(0.0, 0.0), (0.04, 0.002), (0.12, 0.008), (0.25, 0.022),
                              (0.50, 0.055), (0.75, 0.10), (1.0, 0.16)], 128)
    add_volume_layer(pl, recon, 'prob_density', cmaps['energy'], (0.0, prob_max),
                     op_p, cut_octant=True, shade=True, blending='composite',
                     ambient=0.20, diffuse=0.85, specular=0.10)
    add_isosurface(pl, grid, 'prob_density', 0.55 * prob_max, theme['core_light'],
                   0.24, theme=theme, cut_octant=5.4)
    add_cut_faces_scalar(pl, recon, 'prob_density', 4.9, cmaps['energy'],
                         (0.0, prob_max), opacity=0.40, sphere_radius=4.9)
    add_dashed_line(pl, (0.0, 0.0, 0.25), (0.0, 0.0, z_base - warp_depth + 0.05),
                    '#DCEBFA' if theme_name == 'dark' else '#334155',
                    opacity=0.55, line_width=1.2, n_dashes=34, duty=0.5)
    center = (0.0, 0.0, -1.9)
    cam = configure_camera(pl, center=center, radius=6.6, elev=24, azim=35,
                           parallel_scale_factor=1.38, up=(0.0, 0.0, 1.0))
    add_three_point_lights(pl, theme, center, 6.8, cam)
    fg = capture_layer(pl, SIZE, scale)
    check_top(fg, 'g3')
    px_per_unit = (SIZE[1] * 0.5) / cam['parallel_scale']
    n_pts = len(data['points'])

    def hud(ax, W, H, th, dpi):
        draw_top_header(ax, W, H, th, dpi,
                        'E8 SIMULATOR · LAYER 2 · SELF-GRAVITY',
                        'Self-gravitating boson star & curvature well',
                        'ADM conformal gravity on the D6 quasicrystal · 1/8 octant cutaway',
                        f'prob_density max {prob_max:.5f}  ·  grav_potential [{grav_min:.3f}, {grav_max:.3f}]  ·  floor warped by equatorial grav_potential')
        xbar = W - 262
        hud_colorbar(ax, xbar, 350, 16, 210, cmaps['energy'], 0.0, prob_max,
                     [0.0, prob_max * 0.5, prob_max], 'prob_density (star)', th, dpi=dpi,
                     tick_fmt='{:.4f}')
        hud_colorbar(ax, xbar, 650, 16, 210, well_cmap, grav_min, grav_max,
                     [grav_min, 0.5 * (grav_min + grav_max), grav_max],
                     'grav_potential (floor)', th, dpi=dpi, tick_fmt='{:.2f}')
        ph1.draw_nav(ax, W, H, th, dpi, cam, px_per_unit)
        ph1.draw_footer_notes(ax, W, H, th, dpi, [
            f'Source: results/vtu/g3.vtu ({n_pts} vertices / {data["mesh"].n_cells} cells) · 1/8 cutaway · dashed line links star core to well minimum',
            f'Floor: smoothed equatorial grav_potential warp (sigma 1.8; disk r={disk_radius:.1f} a₀, depth {warp_depth:.1f} a₀); polar grid + equipotential contours',
        ])
    return finalize_render(fg, SIZE, theme_name, hud, out_path)


def render_h1a(bundle, theme_name, out_path, scale=1.0):
    data = bundle['data']
    recon = bundle['recon']
    grid = recon['grid']
    R = recon['radius']
    theme = THEMES[theme_name]
    cmaps = get_cmaps(theme_name)
    prob = data['fields']['prob_density']
    adm = data['fields']['adm_psi_c']
    prob_max = float(prob.max())
    adm_min, adm_max = float(adm.min()), float(adm.max())
    adm_rng = adm_max - adm_min
    pl = make_plotter(SIZE, theme, scale=scale)
    z_base = -5.0
    warp_depth = 2.6
    disk_radius = 6.6
    well_cmap = cmaps['well']
    add_warped_metric_floor(pl, recon, 'adm_psi_c', z_base, warp_depth,
                            well_cmap, adm_min, adm_max, deeper='high',
                            disk_radius=disk_radius,
                            grid_color='#DCEBFA' if theme_name == 'dark' else '#1E3A5F',
                            grid_opacity=0.40, n_spokes=12, n_rings=6, smooth_sigma=1.8,
                            contour_levels=np.linspace(adm_min + 0.10 * adm_rng,
                                                       adm_max - 0.10 * adm_rng, 5),
                            contour_color='#BDE8FF' if theme_name == 'dark' else '#1E3A5F',
                            contour_opacity=0.45, contour_width=1.0, alpha=0.88)
    op_p = ph1.opacity_curve([(0.0, 0.0), (0.04, 0.002), (0.12, 0.008), (0.25, 0.022),
                              (0.50, 0.052), (0.75, 0.095), (1.0, 0.15)], 128)
    add_volume_layer(pl, recon, 'prob_density', cmaps['mag_core'], (0.0, prob_max),
                     op_p, cut_octant=True, shade=True, blending='composite',
                     ambient=0.20, diffuse=0.85, specular=0.10)
    add_isosurface(pl, grid, 'prob_density', 0.55 * prob_max, theme['core_light'],
                   0.26, theme=theme, cut_octant=5.4)
    for frac, op in ((0.35, 0.055), (0.62, 0.070)):
        add_isosurface(pl, grid, 'adm_psi_c', adm_min + frac * adm_rng,
                       to_hex(cmaps['h_core'](0.45 + 0.3 * frac)), op,
                       theme=theme, cut_octant=6.2)
    add_cut_faces_scalar(pl, recon, 'adm_psi_c', 6.0, cmaps['h_core'],
                         (adm_min, adm_max), opacity=0.28, sphere_radius=6.0)
    add_dashed_line(pl, (0.0, 0.0, 0.25), (0.0, 0.0, z_base - warp_depth + 0.05),
                    '#DCEBFA' if theme_name == 'dark' else '#334155',
                    opacity=0.55, line_width=1.2, n_dashes=34, duty=0.5)
    center = (0.0, 0.0, -2.0)
    cam = configure_camera(pl, center=center, radius=7.2, elev=24, azim=35,
                           parallel_scale_factor=1.46, up=(0.0, 0.0, 1.0))
    add_three_point_lights(pl, theme, center, 7.2, cam)
    fg = capture_layer(pl, SIZE, scale)
    check_top(fg, 'h1a')
    px_per_unit = (SIZE[1] * 0.5) / cam['parallel_scale']
    n_pts = len(data['points'])

    def hud(ax, W, H, th, dpi):
        draw_top_header(ax, W, H, th, dpi,
                        'E8 SIMULATOR · LAYER 2 · HIGGS REPULSION',
                        'Higgs repulsion rescues the relativistic star',
                        'Conformal volume dilution psi_c^6 on the D6 quasicrystal · 1/8 octant cutaway',
                        f'prob_density max {prob_max:.5f}  ·  adm_psi_c [{adm_min:.4f}, {adm_max:.4f}]  ·  floor warped by -(adm_psi_c - 1)')
        xbar = W - 262
        hud_colorbar(ax, xbar, 350, 16, 210, cmaps['mag_core'], 0.0, prob_max,
                     [0.0, prob_max * 0.5, prob_max], 'prob_density (core)', th, dpi=dpi,
                     tick_fmt='{:.4f}')
        hud_colorbar(ax, xbar, 650, 16, 210, well_cmap, adm_min, adm_max,
                     [adm_min, 0.5 * (adm_min + adm_max), adm_max],
                     'adm_psi_c (shell / floor)', th, dpi=dpi, tick_fmt='{:.3f}')
        ph1.draw_nav(ax, W, H, th, dpi, cam, px_per_unit)
        ph1.draw_footer_notes(ax, W, H, th, dpi, [
            f'Source: results/vtu/h1a_star.vtu ({n_pts} vertices / {data["mesh"].n_cells} cells) · 1/8 cutaway · floor: -(adm_psi_c - 1) warp',
            f'Floor: smoothed equatorial adm_psi_c warp (sigma 1.8; disk r={disk_radius:.1f} a₀, depth {warp_depth:.1f} a₀); concentric shells + dashed core--well line',
        ])
    return finalize_render(fg, SIZE, theme_name, hud, out_path)

def render_h1b(bundle, theme_name, out_path, scale=1.0):
    data = bundle['data']
    recon = bundle['recon']
    grid = recon['grid']
    R = recon['radius']
    theme = THEMES[theme_name]
    cmaps = get_cmaps(theme_name)
    higgs = data['fields']['higgs_vev']
    ricci = data['fields']['ricci_r3']
    adm = data['fields']['adm_psi_c']
    h_min, h_max = float(higgs.min()), float(higgs.max())
    r_max = float(ricci.max())
    a_min, a_max = float(adm.min()), float(adm.max())
    pl = make_plotter(SIZE, theme, scale=scale)
    add_cut_faces_scalar(pl, recon, 'higgs_vev', 6.8, cmaps['higgs'],
                         (h_min, h_max), opacity=0.45, sphere_radius=6.8)
    glass = pv.Sphere(radius=6.8, theta_resolution=128, phi_resolution=128).triangulate().clean()
    glass = clip_octant(smooth_mesh(glass), radius=6.8)
    pl.add_mesh(glass, color=theme['higgs'], opacity=0.14, smooth_shading=True,
                lighting=True, specular=0.5, specular_power=30, show_scalar_bar=False)
    add_cage(pl, theme, radius=7.4, center=(0.0, 0.0, 0.0), alpha_scale=0.55)
    op_r = ph1.opacity_curve([(0.0, 0.0), (0.04, 0.0), (0.12, 0.004), (0.30, 0.016),
                              (0.55, 0.040), (0.80, 0.080), (1.0, 0.120)], 128)
    add_volume_layer(pl, recon, 'ricci_r3', cmaps['energy'], (0.0, r_max),
                     op_r, cut_octant=True, mask_radius=4.6, shade=True,
                     blending='composite', ambient=0.20, diffuse=0.90, specular=0.05)
    add_isosurface(pl, grid, 'ricci_r3', 0.22 * r_max,
                   to_hex(cmaps['energy'](0.80)), 0.55, theme=theme,
                   cut_octant=6.8, inner_only_radius=2.0)
    levels_adm = [a_min + f * (a_max - a_min) for f in (0.03, 0.08, 0.14, 0.22, 0.34, 0.55)]
    add_cut_face_contours(pl, recon, 'adm_psi_c', 6.7, levels_adm,
                          '#F8FAFC' if theme_name == 'dark' else '#0F172A',
                          opacity=0.65, line_width=1.1)
    center = (0.0, 0.0, 0.30)
    cam = configure_camera(pl, center=center, radius=7.0, elev=24, azim=35,
                           parallel_scale_factor=1.54, up=(0.0, 0.0, 1.0))
    add_three_point_lights(pl, theme, center, 7.2, cam)
    fg = capture_layer(pl, SIZE, scale)
    check_top(fg, 'h1b')
    px_per_unit = (SIZE[1] * 0.5) / cam['parallel_scale']
    n_pts = len(data['points'])

    def hud(ax, W, H, th, dpi):
        draw_top_header(ax, W, H, th, dpi,
                        'E8 SIMULATOR · LAYER 2 · CURVATURE CORE',
                        'Curved-space Higgs core & Ricci curvature',
                        'Three-field 1/8 cutaway on the D6 quasicrystal',
                        f'higgs_vev [{h_min:.3f}, {h_max:.3f}]  ·  ricci_r3 [0, {r_max:.3f}]  ·  adm_psi_c [{a_min:.3f}, {a_max:.3f}]')
        xbar = W - 262
        hud_colorbar(ax, xbar, 350, 16, 210, cmaps['higgs'], h_min, h_max,
                     [h_min, 0.5 * (h_min + h_max), h_max], 'higgs_vev', th,
                     dpi=dpi, tick_fmt='{:.2f}')
        hud_colorbar(ax, xbar, 650, 16, 210, cmaps['energy'], 0.0, r_max,
                     [0.0, r_max * 0.5, r_max], 'ricci_r3', th, dpi=dpi,
                     tick_fmt='{:.2f}')
        ph1.draw_legend_item(ax, W - 460, 930, th['text_muted'],
                             'cut faces: adm_psi_c contours', th, dpi)
        ph1.draw_nav(ax, W, H, th, dpi, cam, px_per_unit)
        ph1.draw_footer_notes(ax, W, H, th, dpi, [
            f'Source: results/vtu/h1b_higgs_core.vtu ({n_pts} vertices / {data["mesh"].n_cells} cells) · 1/8 cutaway with 3 orthogonal cut faces',
            f'Thin-plate RBF reconstruction {recon["n"]}^3 · cut faces: higgs_vev fill + adm_psi_c contours ({len(levels_adm)} levels) · ricci_r3 volume + core isosurface',
            'ricci_r3 volume restricted to interior core r <= 4.6 a₀ (outer boundary stencil excluded)',
        ])
    return finalize_render(fg, SIZE, theme_name, hud, out_path)


def render_m1(bundle, theme_name, out_path, scale=1.0):
    data = bundle['data']
    recon = bundle['recon']
    grid = recon['grid']
    R = recon['radius']
    theme = THEMES[theme_name]
    cmaps = get_cmaps(theme_name)
    dens = data['fields']['monopole_gs_density']
    dens_max = float(dens.max())
    pl = make_plotter(SIZE, theme, scale=scale)
    add_cage(pl, theme, radius=R * 1.14, center=(0.0, 0.0, 0.0), alpha_scale=0.9)
    add_lattice_edges(pl, theme, data['edges'], opacity=1.1, line_width=0.75)
    add_point_cloud(pl, theme, data['points'], point_size=3.2, opacity=0.55,
                    halo_scale=2.6)
    shell_levels = [(0.22, 0.16, 0.25), (0.45, 0.22, 0.55), (0.72, 0.32, 0.82)]
    for lvl, op, ct in shell_levels:
        add_isosurface(pl, grid, 'monopole_gs_density', lvl * dens_max,
                       to_hex(cmaps['plasma'](ct)), op, theme=theme, cut_octant=4.3)
    add_cut_faces_scalar(pl, recon, 'monopole_gs_density', R * 0.985,
                         cmaps['plasma'], (0.0, dens_max), opacity=0.22,
                         sphere_radius=R * 0.985)
    core_halo = pv.Sphere(radius=0.27, theta_resolution=40, phi_resolution=24)
    pl.add_mesh(core_halo, color='#8CE3FF' if theme_name == 'dark' else '#0369A1',
                opacity=0.18, lighting=False, show_scalar_bar=False)
    core = pv.Sphere(radius=0.11, theta_resolution=40, phi_resolution=24)
    pl.add_mesh(core, color='#E8FAFF' if theme_name == 'dark' else '#075985',
                opacity=1.0, lighting=True, specular=0.8, specular_power=30,
                show_scalar_bar=False)
    add_radial_field_lines(pl, (0.0, 0.0, 0.0), 0.25, R * 1.10, n_lines=12,
                           color='#8CE3FF' if theme_name == 'dark' else '#0369A1',
                           opacity=0.22 if theme_name == 'dark' else 0.18,
                           line_width=1.0, tube_radius=0.007)
    s_dir = np.array([0.36, -0.56, 0.75])
    s_dir = s_dir / np.linalg.norm(s_dir)
    string_end = s_dir * (R * 1.12)
    add_dashed_line(pl, (0.0, 0.0, 0.0), string_end,
                    '#93C5FD' if theme_name == 'dark' else '#1D4ED8',
                    opacity=0.75, line_width=1.6, n_dashes=36, duty=0.5)
    center = (0.0, 0.0, 0.12)
    cam = configure_camera(pl, center=center, radius=4.45, elev=22, azim=38,
                           parallel_scale_factor=1.42, up=(0.0, 0.0, 1.0))
    add_three_point_lights(pl, theme, center, 4.6, cam)
    fg = capture_layer(pl, SIZE, scale)
    check_top(fg, 'm1')
    px_per_unit = (SIZE[1] * 0.5) / cam['parallel_scale']
    string_mid = string_end * 1.06
    lp = project_to_pixels(string_mid, cam, SIZE)
    string_label = (lp[0] + 18, lp[1] - 8)
    n_pts = len(data['points'])

    def hud(ax, W, H, th, dpi):
        draw_top_header(ax, W, H, th, dpi,
                        'E8 SIMULATOR · LAYER 1 · DIRAC MONOPOLE',
                        'Dirac monopole & gauge-invisible string',
                        'Hollow monopole ground-state shell on the D6 quasicrystal · 1/8 cutaway',
                        f'monopole_gs_density max {dens_max:.4f}  ·  {n_pts} vertices  ·  thin-plate RBF reconstruction {recon["n"]}^3')
        xbar = W - 262
        hud_colorbar(ax, xbar, 360, 16, 280, cmaps['plasma'], 0.0, dens_max,
                     [0.0, dens_max * 0.5, dens_max], 'monopole_gs_density', th,
                     dpi=dpi, tick_fmt='{:.3f}')
        hud_text(ax, string_label[0], string_label[1],
                 'Dirac string (gauge-invisible, ΔE < 1e-13)', 14,
                 th['text_muted'], dpi=dpi, family='Menlo', alpha=0.85)
        ph1.draw_nav(ax, W, H, th, dpi, cam, px_per_unit)
        ph1.draw_footer_notes(ax, W, H, th, dpi, [
            f'Source: results/vtu/m1.vtu ({n_pts} vertices / {data["mesh"].n_cells} cells) · 1/8 cutaway · 3 cut faces show monopole_gs_density',
            'Origin marker: Dirac monopole core (canonical n_D = 5, g_m = 5/2); 12 radial field lines and dashed Dirac string are schematic',
        ])
    return finalize_render(fg, SIZE, theme_name, hud, out_path)


def render_qg2a(bundle, theme_name, out_path, scale=1.0):
    data = bundle['data']
    recon = bundle['recon']
    grid = recon['grid']
    R = recon['radius']
    theme = THEMES[theme_name]
    cmaps = get_cmaps(theme_name)
    rho = data['fields']['rho_superpos']
    gdiff = data['fields']['grav_potential_diff']
    rho_max = float(rho.max())
    g_abs = max(abs(float(gdiff.min())), abs(float(gdiff.max())))
    peak_idx = np.argsort(rho)[-4:]
    peak_pts = data['points'][peak_idx]
    order = np.argsort(peak_pts[:, 0])
    peak_pts = peak_pts[order]
    peak_vals = rho[peak_idx][order]
    labels = ['L1', 'R1', 'L2', 'R2']
    pl = make_plotter(SIZE, theme, scale=scale)
    # faint D6 point cloud omitted in this panel to keep the mass markers dominant
    z_floor = -R * 0.74
    add_slice_plane(pl, recon, 'grav_potential_diff', z_floor, cmaps['RdBu_r'],
                    -g_abs, g_abs, alpha_max=0.88, alpha_gamma=0.70, alpha_start=0.0,
                    signed=True, fade_radius=0.88, size_scale=1.0)
    add_slice_contours(pl, recon, 'grav_potential_diff', z_floor,
                       levels=[-0.55 * g_abs, -0.30 * g_abs, 0.30 * g_abs, 0.55 * g_abs],
                       color='#EAF2FC' if theme_name == 'dark' else '#334155',
                       opacity=0.55, line_width=1.10, fade_radius=0.85)
    col_pos = to_hex(cmaps['RdBu_r'](0.82))
    col_neg = to_hex(cmaps['RdBu_r'](0.18))
    for lvl_f, op in ((0.22, 0.16), (0.45, 0.30)):
        for sgn, color in ((1.0, col_pos), (-1.0, col_neg)):
            add_isosurface(pl, grid, 'grav_potential_diff', sgn * lvl_f * g_abs,
                           color, op, theme=theme)
    core_col = '#FFF1C4' if theme_name == 'dark' else '#B45309'
    halo_col = '#FFF8E7' if theme_name == 'dark' else '#FEF3C7'
    for p, v in zip(peak_pts, peak_vals):
        halo = pv.Sphere(radius=0.58, theta_resolution=36, phi_resolution=24)
        halo.translate(tuple(p), inplace=True)
        pl.add_mesh(halo, color=halo_col, opacity=0.22, lighting=False,
                    show_scalar_bar=False)
        sphere = pv.Sphere(radius=0.42, theta_resolution=40, phi_resolution=28)
        sphere.translate(tuple(p), inplace=True)
        pl.add_mesh(sphere, color=core_col, opacity=0.96, smooth_shading=True,
                    lighting=True, specular=0.85, specular_power=30,
                    show_scalar_bar=False)
    for pair_idx in (0, 1):
        p0 = peak_pts[2 * pair_idx]
        p1 = peak_pts[2 * pair_idx + 1]
        t = np.linspace(0.0, 1.0, 80)
        arc = (1.0 - t)[:, None] * p0 + t[:, None] * p1
        arc[:, 2] += 1.2 * np.sin(np.pi * t)
        lines = np.hstack([[len(arc)], np.arange(len(arc))]).astype(np.int64)
        poly = pv.PolyData(arc, lines=lines).tube(radius=0.045, n_sides=8)
        pl.add_mesh(poly, color='#FFD27A' if theme_name == 'dark' else '#B45309',
                    opacity=0.75, lighting=False, show_scalar_bar=False)
    center = (0.0, 0.0, -1.4)
    cam = configure_camera(pl, center=center, radius=R, elev=24, azim=-62,
                           parallel_scale_factor=0.86, up=(0.0, 0.0, 1.0))
    add_three_point_lights(pl, theme, center, R * 0.9, cam)
    fg = capture_layer(pl, SIZE, scale)
    check_top(fg, 'qg2a')
    px_per_unit = (SIZE[1] * 0.5) / cam['parallel_scale']
    label_pos = []
    for p in peak_pts:
        proj = project_to_pixels(p, cam, SIZE)
        label_pos.append((proj[0], proj[1] + 72))
    n_pts = len(data['points'])

    def hud(ax, W, H, th, dpi):
        draw_top_header(ax, W, H, th, dpi,
                        'E8 SIMULATOR · LAYER 1 · Q4a BMV SETUP',
                        'BMV gravity-induced entanglement setup',
                        'Two mass superpositions coupled by a non-separable gravitational potential',
                        f'rho_superpos peaks: 4 vertices · max {rho_max:.4f}  ·  grav_potential_diff max |dΦ| = {g_abs:.3f}')
        xbar = W - 262
        hud_colorbar(ax, xbar, 360, 16, 280, cmaps['RdBu_r'], -g_abs, g_abs,
                     [-g_abs, 0.0, g_abs], 'grav_potential_diff', th, dpi=dpi,
                     tick_fmt='{:.2f}')
        for lab, lp, p in zip(labels, label_pos, peak_pts):
            hud_text(ax, lp[0], lp[1], lab, 20, th['text'], dpi=dpi,
                     family='Menlo', weight='bold', ha='center', va='top', alpha=0.92)
        ph1.draw_nav(ax, W, H, th, dpi, cam, px_per_unit)
        coords_txt = ', '.join('{:.2f}'.format(float(p[0])) for p in peak_pts)
        ph1.draw_footer_notes(ax, W, H, th, dpi, [
            f'Source: results/vtu/qg2a_bmv_setup.vtu ({n_pts} vertices / {data["mesh"].n_cells} cells) · full 3D volume · floor: equatorial grav_potential_diff slice',
            f'Mass markers at top-4 rho_superpos vertices (x = {coords_txt} a₀; labels L1/R1/L2/R2 by x order); connecting arcs are schematic',
        ])
    return finalize_render(fg, SIZE, theme_name, hud, out_path)


def render_s1(bundle, theme_name, out_path, scale=1.0):
    data = bundle['data']
    recon = bundle['recon']
    grid = recon['grid']
    R = recon['radius']
    theme = THEMES[theme_name]
    cmaps = get_cmaps(theme_name)
    prob = data['fields']['prob_density']
    psi = data['fields']['psi_real']
    prob_max = float(prob.max())
    psi_min, psi_max = float(psi.min()), float(psi.max())
    clip_c = 0.02
    vis_r = 8.2
    pl = make_plotter(SIZE, theme, scale=scale)
    add_cage(pl, theme, radius=vis_r * 1.09, center=(0.0, 0.0, 0.0), alpha_scale=0.85)
    boundary = pv.Sphere(radius=vis_r, theta_resolution=128, phi_resolution=128).triangulate().clean()
    boundary = clip_octant(smooth_mesh(boundary), radius=vis_r)
    pl.add_mesh(boundary, color='#93C5FD' if theme_name == 'dark' else '#0B7FA8',
                opacity=0.12, smooth_shading=True, lighting=True, specular=0.4,
                specular_power=25, show_scalar_bar=False)
    add_cut_faces_scalar(pl, recon, 'psi_real', vis_r, cmaps['RdBu_r'],
                         (-clip_c, clip_c), opacity=0.88, sphere_radius=vis_r)
    for lvl, op in ((0.00018, 0.07),):
        add_isosurface(pl, grid, 'prob_density', lvl, '#8FD8FF' if theme_name == 'dark' else '#0B7FA8',
                       op, theme=theme, cut_octant=vis_r * 1.01)
    r_pts = np.linalg.norm(data['points'], axis=1)
    shell_pts = data['points'][r_pts <= vis_r]
    if shell_pts.size:
        add_point_cloud(pl, theme, shell_pts, point_size=1.6, opacity=0.14,
                        halo=False, lighting=False)
    center = (0.0, 0.0, 0.2)
    cam = configure_camera(pl, center=center, radius=vis_r, elev=24, azim=35,
                           parallel_scale_factor=1.48, up=(0.0, 0.0, 1.0))
    add_three_point_lights(pl, theme, center, vis_r * 1.05, cam)
    fg = capture_layer(pl, SIZE, scale)
    check_top(fg, 's1')
    px_per_unit = (SIZE[1] * 0.5) / cam['parallel_scale']
    n_pts = len(data['points'])

    def hud(ax, W, H, th, dpi):
        draw_top_header(ax, W, H, th, dpi,
                        'E8 SIMULATOR · LAYER 1 · Q1 LIGHTCONE',
                        '3D causal light cone & Chebyshev wavefronts',
                        't = 32 Chebyshev evolution on the D6 quasicrystal · 1/8 octant cutaway',
                        f'prob_density max {prob_max:.4f}  ·  psi_real [{psi_min:.4f}, {psi_max:.4f}]  ·  {n_pts} VTU vertices')
        xbar = W - 262
        hud_colorbar(ax, xbar, 360, 16, 280, cmaps['RdBu_r'], -clip_c, clip_c,
                     [-clip_c, 0.0, clip_c], 'psi_real (clipped scale)', th,
                     dpi=dpi, tick_fmt='{:.2f}')
        hud_text(ax, W - 92, 668,
                 f'psi_real scale clipped to +/-{clip_c:.2f}',
                 13.5, th['text_muted'], dpi=dpi, family='Menlo', alpha=0.75, ha='right')
        hud_text(ax, W - 92, 690,
                 f'full VTU range [{psi_min:.3f}, {psi_max:.3f}]',
                 13.5, th['text_muted'], dpi=dpi, family='Menlo', alpha=0.75, ha='right')
        ph1.draw_legend_item(ax, W - 460, 770,
                             '#BFE9FF' if theme_name == 'dark' else '#0B7FA8',
                             'prob_density wavefront shell', th, dpi)
        ph1.draw_nav(ax, W, H, th, dpi, cam, px_per_unit)
        ph1.draw_footer_notes(ax, W, H, th, dpi, [
            f'Source: results/vtu/s1_lightcone_t32.vtu ({n_pts} vertices / {data["mesh"].n_cells} cells) · 1/8 cutaway with 3 orthogonal psi_real cut faces',
            f'Gaussian-kernel reconstruction {recon["n"]}^3 · cut faces clipped to r <= {vis_r:.1f} a₀ (VTU extends to r = {R:.2f} a₀) · outer shell: prob_density isosurfaces',
        ])
    return finalize_render(fg, SIZE, theme_name, hud, out_path)

STRIP_SIZE = (2800, 920)
STRIP_PANEL_W, STRIP_PANEL_H = 528, 555
STRIP_PANEL_Y = 230
STRIP_PANEL_XS = [40, 588, 1136, 1684, 2232]


def render_scatter_strip(bundle, theme_name, out_path, scale=1.0):
    frames = bundle['frames']
    theme = THEMES[theme_name]
    cmaps = get_cmaps(theme_name)
    centroids = []
    for item in frames:
        data = item['data']
        pts = data['points']
        prob = data['fields']['prob_density']
        w = prob / max(float(prob.sum()), 1e-30)
        centroids.append((pts * w[:, None]).sum(axis=0))
    centroids = np.asarray(centroids, dtype=np.float64)
    y0, z0 = float(centroids[0, 1]), float(centroids[0, 2])
    trail_col = '#FFD27A' if theme_name == 'dark' else '#B45309'
    ref_col = '#A8B6C8' if theme_name == 'dark' else '#64748B'
    field_col = '#8CE3FF' if theme_name == 'dark' else '#0369A1'
    core_col = '#E8FAFF' if theme_name == 'dark' else '#075985'
    iso_levels = [(0.035, 0.86, 0.34), (0.010, 0.65, 0.24), (0.002, 0.42, 0.18)]
    fg_panels = []
    cams = []
    for idx, item in enumerate(frames):
        data = item['data']
        recon = item['recon']
        grid = recon['grid']
        pl = make_plotter((STRIP_PANEL_W, STRIP_PANEL_H), theme, scale=scale)
        for lvl, ct, op in iso_levels:
            add_isosurface(pl, grid, 'prob_density', lvl,
                           to_hex(cmaps['energy'](ct)), op, theme=theme)
        add_radial_field_lines(pl, (0.0, 0.0, 0.0), 0.20, 4.2, n_lines=8,
                               color=field_col, opacity=0.30,
                               tube_radius=0.012)
        halo = pv.Sphere(radius=0.30, theta_resolution=30, phi_resolution=18)
        pl.add_mesh(halo, color=field_col, opacity=0.16, lighting=False,
                    show_scalar_bar=False)
        core = pv.Sphere(radius=0.14, theta_resolution=30, phi_resolution=18)
        pl.add_mesh(core, color=core_col, opacity=1.0, lighting=True,
                    specular=0.8, specular_power=30, show_scalar_bar=False)
        add_dashed_line(pl, (-4.8, y0, z0), (1.4, y0, z0), ref_col,
                        opacity=0.78, line_width=1.3, n_dashes=46, duty=0.5)
        trail = centroids[:idx + 1]
        if len(trail) >= 2:
            pts3 = np.asarray(trail, dtype=np.float64)
            lines = np.hstack([[len(pts3)], np.arange(len(pts3))]).astype(np.int64)
            poly = pv.PolyData(pts3, lines=lines).tube(radius=0.050, n_sides=8)
            pl.add_mesh(poly, color=trail_col, opacity=0.95, lighting=False,
                        show_scalar_bar=False)
        add_point_cloud(pl, theme, np.asarray(trail), point_size=8.0,
                        opacity=0.95, color=trail_col, halo=True, halo_scale=2.4)
        if idx == 4:
            ref_pt = np.array([float(centroids[4, 0]), y0, z0])
            add_dashed_line(pl, ref_pt, centroids[4], trail_col,
                            opacity=0.75, line_width=1.4, n_dashes=10, duty=0.65)
        center = (-0.8, 1.05, -0.10)
        cam = configure_camera(pl, center=center, radius=5.2, elev=22, azim=-68,
                               parallel_scale_factor=0.90, up=(0.0, 0.0, 1.0))
        add_three_point_lights(pl, theme, center, 5.5, cam)
        fg = capture_layer(pl, (STRIP_PANEL_W, STRIP_PANEL_H), scale)
        top_local = foreground_top_y(fg)
        if top_local is not None and top_local + STRIP_PANEL_Y < 245:
            print('[WARN] scatter panel {}: top y={}'.format(
                idx, top_local + STRIP_PANEL_Y), flush=True)
        fg_panels.append(fg)
        cams.append(cam)
    canvas = Image.new('RGBA', STRIP_SIZE, (0, 0, 0, 0))
    for idx, fg in enumerate(fg_panels):
        canvas.alpha_composite(Image.fromarray(fg), (STRIP_PANEL_XS[idx], STRIP_PANEL_Y))
    fg_full = np.asarray(canvas)
    cam = cams[0]
    px_per_unit = (STRIP_PANEL_H * 0.5) / cam['parallel_scale']
    final_dy = float(centroids[4, 1] - centroids[0, 1])
    final_dz = float(centroids[4, 2] - centroids[0, 2])
    final_label_pos = (STRIP_PANEL_XS[4] + 46,
                       STRIP_PANEL_Y + STRIP_PANEL_H - 70)
    times = [0, 10, 20, 30, 40]
    levels_txt = ' / '.join('{:.3f}'.format(v[0]) for v in sorted(iso_levels))

    def hud(ax, W, H, th, dpi):
        if not ph1.BOOK_PLATE:
            hud_text(ax, 40, 32, 'E8 SIMULATOR · LAYER 1 · Q1 MONOPOLE SCATTER', 14,
                     th['kicker'], dpi=dpi, weight='semibold', alpha=0.95)
            hud_text(ax, 40, 52, 'Monopole wavepacket scattering · 5-frame strip', 34,
                     th['text'], dpi=dpi, weight='bold')
            hud_text(ax, 40, 98,
                     '3D complex wavepacket deflected by the n_D = 5 Dirac monopole · same camera, t = 0 to 40',
                     17, th['text_muted'], dpi=dpi, alpha=0.96)
            hud_text(ax, 40, 126,
                     'gold trail: cumulative prob_density-weighted centroids · dashed: free straight reference along +x',
                     14, th['text_muted'], dpi=dpi, family='Menlo', alpha=0.92)
        ph1.draw_legend_item(ax, W - 620, 60, trail_col,
                             'cumulative measured centroid trail', th, dpi, width=20, size=13.5)
        ph1.draw_legend_item(ax, W - 620, 86, ref_col,
                             'free straight reference along +x', th, dpi, width=20, size=13.5)
        for idx, x0 in enumerate(STRIP_PANEL_XS):
            hud_text(ax, x0 + 4, 182, 'frame {} · t = {}'.format(idx, times[idx]),
                     16, th['text'], dpi=dpi, family='Menlo', weight='bold', alpha=0.95)
            c = centroids[idx]
            hud_text(ax, x0 + 4, 204,
                     'centroid ({:.3f}, {:.3f}, {:.3f})'.format(float(c[0]), float(c[1]), float(c[2])),
                     13, th['text_muted'], dpi=dpi, family='Menlo', alpha=0.88)
        hud_text(ax, final_label_pos[0], final_label_pos[1],
                 'Δz = {:.4f} a₀'.format(final_dz), 13,
                 trail_col, dpi=dpi, family='Menlo', alpha=0.95)
        hud_trihedron(ax, 64, H - 52, 30, cam, th, dpi=dpi)
        length_world, length_px = pick_scale_length(px_per_unit, target_px=110.0)
        hud_scale_bar(ax, 124, H - 42, length_px, '{:g} a₀'.format(length_world),
                      th, dpi=dpi)
        ph1.draw_footer_notes(ax, W, H, th, dpi, [
            f'Source: results/vtu/m1_scatter.pvd (f00..f04, 5 frames) · prob_density-weighted centroids from VTU points · shared prob_density iso levels {levels_txt}',
            f'Free reference: straight line along +x through frame-0 centroid (y = {y0:.3f}, z = {z0:.3f} a₀) · 8 radial field lines and monopole core marker are schematic',
            f'Final centroid shift vs free reference: Δy = {final_dy:.4f} a₀, Δz = {final_dz:.4f} a₀ · shared iso scale across all frames',
        ])
    return finalize_render(fg_full, STRIP_SIZE, theme_name, hud, out_path)


HEROES = {
    'c2': ('fig3d_01_d6_quasicrystal_lattice.png', render_c2),
    'g2': ('fig3d_03_tidal_strain_orbital.png', render_g2),
    'g3': ('fig3d_04_self_gravity_boson_star.png', render_g3),
    'h1a': ('fig3d_05_higgs_collapse_rescue.png', render_h1a),
    'h1b': ('fig3d_06_higgs_curved_ricci_core.png', render_h1b),
    'm1': ('fig3d_07_dirac_monopole_2i.png', render_m1),
    'qg2a': ('fig3d_09_bmv_gravity_entanglement.png', render_qg2a),
    's1': ('fig3d_11_3d_lightcone_chebyshev.png', render_s1),
    'scatter': ('fig3d_13_monopole_scatter_strip.png', render_scatter_strip),
}


def main():
    ap = argparse.ArgumentParser(description='Render Phase V2 showcase gallery')
    ap.add_argument('--only', default='', help='comma list: c2,g2,g3,h1a,h1b,m1,qg2a,s1,scatter')
    ap.add_argument('--theme', default='both', choices=['both', 'dark', 'light'])
    ap.add_argument('--scale', type=float, default=1.0, help='render supersampling factor')
    ap.add_argument('--n-grid', type=int, default=112)
    ap.add_argument('--single', default='', help='debug single hero')
    ap.add_argument('--book-plate', action='store_true',
                    help='write clean book plates to docs/assets/showcase/book (light theme)')
    args = ap.parse_args()
    only = [s.strip() for s in args.only.split(',') if s.strip()] or None
    if args.single:
        only = [args.single]
    ph1.BOOK_PLATE = args.book_plate
    themes = ['light'] if args.book_plate else (['dark', 'light'] if args.theme == 'both' else [args.theme])
    t0 = time.time()
    bundles = build_bundles(only=only, n_grid=args.n_grid)
    print('reconstruction done in {:.1f}s'.format(time.time() - t0), flush=True)
    for key, bundle in bundles.items():
        if key not in HEROES:
            continue
        filename, func = HEROES[key]
        for theme_name in themes:
            out_path = OUT_ROOT / ('book' if args.book_plate else theme_name) / filename
            t1 = time.time()
            func(bundle, theme_name, out_path, scale=args.scale)
            if args.book_plate:
                ph1.crop_book_plate(out_path)
            print('wrote {} ({:.1f}s)'.format(out_path, time.time() - t1), flush=True)
    print('all done in {:.1f}s'.format(time.time() - t0), flush=True)


if __name__ == '__main__':
    main()
