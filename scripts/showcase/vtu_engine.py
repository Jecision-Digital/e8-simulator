# Shared visual engine for e8-simulator showcase renders (Phase V1).
# Reads real VTU data only; never writes or modifies source data.
import os
import tempfile
from pathlib import Path

os.environ.setdefault('MPLCONFIGDIR', os.path.join(tempfile.gettempdir(), 'e8_viz_mpl'))

import numpy as np
import pyvista as pv
from scipy.spatial import cKDTree
from scipy.interpolate import RBFInterpolator
from scipy.interpolate import CubicSpline
from scipy.interpolate import RegularGridInterpolator
from scipy.ndimage import gaussian_filter
from scipy.ndimage import distance_transform_edt
from PIL import Image
import matplotlib
matplotlib.use('Agg')
from matplotlib.figure import Figure
from matplotlib.backends.backend_agg import FigureCanvasAgg
from matplotlib.colors import LinearSegmentedColormap

pv.OFF_SCREEN = True

# ---------------------------------------------------------------------------
# Theme tokens
# ---------------------------------------------------------------------------
THEMES = {
    'dark': {
        'name': 'dark',
        'bg_inner': '#0F172A',
        'bg_outer': '#070B14',
        'text': '#EAF2FC',
        'text_muted': '#9CB0C9',
        'kicker': '#8FC2F0',
        'line': '#94A7BE',
        'axis_x': '#7DD3FC',
        'axis_y': '#FCA5A5',
        'axis_z': '#FDE68A',
        'cage': '#9CC9E8',
        'cage_alpha': 0.16,
        'lattice_point': '#DCEBFA',
        'lattice_edge': '#7FB6D9',
        'lattice_edge_alpha': 0.12,
        'pos': '#FF8B3D',
        'neg': '#19C2FF',
        'qg_neg': '#5B7CFA',
        'qg_pos': '#FFB13D',
        'higgs': '#4CB7E8',
        'higgs_dark': '#123E7A',
        'h_core': '#5CE1FF',
        'h_core_dark': '#0B4C75',
        's_haze': '#8B5CF6',
        'wall_light': '#FFC857',
        'wall_mid': '#FF9838',
        'wall_deep': '#A61B29',
        'core_light': '#FFB84D',
        'core_mid': '#FF8A1F',
        'core_deep': '#7F1D1D',
        'orb_halo_alpha': 0.22,
        'orb_solid_alpha': 0.94,
        'cage_glow_alpha': 0.07,
        'floor_alpha': 0.62,
        'bloom': True,
        'bloom_gain': 0.34,
        'bloom_threshold': 0.52,
        'vignette': 0.20,
        'ring_color': '#FFD27A',
        'ring_ref_color': '#A8B6C8',
        'arrow_color': '#F2C879',
    },
    'light': {
        'name': 'light',
        'bg_inner': '#FFFFFF',
        'bg_outer': '#FFFFFF',
        'text': '#101828',
        'text_muted': '#526077',
        'kicker': '#175C8A',
        'line': '#5C6B80',
        'axis_x': '#0369A1',
        'axis_y': '#B91C1C',
        'axis_z': '#A16207',
        'cage': '#334155',
        'cage_alpha': 0.30,
        'lattice_point': '#26364A',
        'lattice_edge': '#4B647E',
        'lattice_edge_alpha': 0.20,
        'pos': '#C2410C',
        'neg': '#0369A1',
        'qg_neg': '#2F3A9E',
        'qg_pos': '#B45309',
        'higgs': '#1C78A8',
        'higgs_dark': '#0B3558',
        'h_core': '#0B7FA8',
        'h_core_dark': '#063B58',
        's_haze': '#6D4AC9',
        'wall_light': '#B45309',
        'wall_mid': '#D9480F',
        'wall_deep': '#7F1D1D',
        'core_light': '#D97706',
        'core_mid': '#C2410C',
        'core_deep': '#7F1D1D',
        'orb_halo_alpha': 0.20,
        'orb_solid_alpha': 0.95,
        'cage_glow_alpha': 0.0,
        'floor_alpha': 0.55,
        'bloom': False,
        'bloom_gain': 0.0,
        'bloom_threshold': 0.7,
        'vignette': 0.0,
        'ring_color': '#B45309',
        'ring_ref_color': '#64748B',
        'arrow_color': '#B8862F',
    },
}


def _cmap(name, stops):
    return LinearSegmentedColormap.from_list(name, stops)


def get_cmaps(theme_name):
    t = THEMES[theme_name]
    mid = '#F4F7FB' if theme_name == 'dark' else '#F8FAFC'
    well_stops = (['#0C1D36', '#164E7A', '#38BDF8'] if theme_name == 'dark'
                  else ['#E6F2FA', '#2E7DB5', '#0B3558'])
    return {
        'c3_bipolar': _cmap('c3_bipolar', [t['neg'], mid, t['pos']]),
        'qg_bipolar': _cmap('qg_bipolar', [t['qg_neg'], mid, t['qg_pos']]),
        'higgs': _cmap('higgs', [t['higgs_dark'], t['higgs'], '#C6F2FF']),
        'h_core': _cmap('h_core', [t['h_core_dark'], t['h_core'], '#D4F8FF']),
        's_haze': _cmap('s_haze', ['#2A1258', t['s_haze'], '#C4B5FD']),
        'wall': _cmap('wall', [t['wall_deep'], t['wall_mid'], t['wall_light']]),
        'mag_core': _cmap('mag_core', [t['core_deep'], t['core_mid'], t['core_light']]),
        'energy': matplotlib.colormaps['inferno'],
        'magma': matplotlib.colormaps['magma'],
        'viridis': matplotlib.colormaps['viridis'],
        'cividis': matplotlib.colormaps['cividis'],
        'plasma': matplotlib.colormaps['plasma'],
        'RdBu_r': matplotlib.colormaps['RdBu_r'],
        'well': _cmap('well', well_stops),
    }


# ---------------------------------------------------------------------------
# Data loading and reconstruction
# ---------------------------------------------------------------------------
GEO_FIELDS = ('star0', 'window_weight', 'r_par')


def load_vtu(path, fields=None):
    mesh = pv.read(str(path))
    if fields is None:
        fields = [n for n in mesh.array_names if n not in GEO_FIELDS]
    points = np.asarray(mesh.points, dtype=np.float64)
    arrays = {f: np.asarray(mesh[f], dtype=np.float64).ravel() for f in fields}
    radius = float(np.linalg.norm(points, axis=1).max())
    edges = mesh.extract_all_edges()
    return {
        'path': str(path),
        'mesh': mesh,
        'edges': edges,
        'points': points,
        'fields': arrays,
        'fields_list': list(fields),
        'radius': radius,
        'bounds': tuple(mesh.bounds),
    }


def reconstruct_grid(data, fields, n_grid=128, method='gauss', k=24, h=0.06,
                     rbf_kernel='thin_plate_spline', rbf_smoothing=1e-6,
                     box_radius=None, mask_radius=None, outside_mode='zero',
                     clip_to_data=True):
    points = data['points']
    R = float(box_radius if box_radius is not None else data['radius'] * 1.005)
    coords = np.linspace(-R, R, n_grid)
    X, Y, Z = np.meshgrid(coords, coords, coords, indexing='ij')
    flat = np.column_stack([X.ravel(order='F'), Y.ravel(order='F'), Z.ravel(order='F')])
    n_total = len(flat)
    vals = {f: np.zeros(n_total, dtype=np.float64) for f in fields}
    if method == 'gauss':
        tree = cKDTree(points / R)
        q = flat / R
        chunk = 200000
        for f in fields:
            arr_src = data['fields'][f]
            out = np.empty(n_total, dtype=np.float64)
            for start in range(0, n_total, chunk):
                qs = q[start:start + chunk]
                d, idx = tree.query(qs, k=k, workers=-1)
                w = np.exp(-(d / h) ** 2)
                ws = np.maximum(w.sum(axis=1), 1e-12)
                out[start:start + chunk] = (w * arr_src[idx]).sum(axis=1) / ws
            vals[f] = out
    elif method == 'radial':
        rr = np.linalg.norm(points, axis=1)
        keys = np.round(rr, 5)
        uniq = np.unique(keys)
        rflat = np.linalg.norm(flat, axis=1)
        for f in fields:
            src = data['fields'][f]
            means = np.array([src[keys == u].mean() for u in uniq], dtype=np.float64)
            order = np.argsort(uniq)
            spl = CubicSpline(uniq[order], means[order], bc_type='natural',
                              extrapolate=False)
            out = spl(np.clip(rflat, 0.0, uniq.max()))
            out = np.where(np.isfinite(out), out, 0.0)
            vals[f] = out
    elif method == 'rbf':
        p = points / R
        rnorm = np.linalg.norm(flat / R, axis=1)
        rad = (mask_radius if mask_radius is not None else R) / R
        inside_idx = np.flatnonzero(rnorm <= rad)
        for f in fields:
            rbf = RBFInterpolator(p, data['fields'][f], kernel=rbf_kernel,
                                  smoothing=rbf_smoothing, degree=1, neighbors=None)
            out = np.empty(len(inside_idx), dtype=np.float64)
            for start in range(0, len(inside_idx), 15000):
                sl = inside_idx[start:start + 15000]
                out[start:start + 15000] = rbf(flat[sl] / R)
            vals[f][inside_idx] = out
    else:
        raise ValueError('unknown reconstruction method ' + str(method))
    if outside_mode == 'zero':
        rad = (mask_radius if mask_radius is not None else data['radius']) / R
        rnorm = np.linalg.norm(flat / R, axis=1)
        outside = rnorm > rad
        for f in fields:
            vals[f][outside] = 0.0
    elif outside_mode == 'nearest':
        rad = (mask_radius if mask_radius is not None else data['radius']) / R
        rnorm = np.linalg.norm(flat / R, axis=1)
        mask_inside = (rnorm <= rad).reshape((n_grid, n_grid, n_grid), order='F')
        _, inds = distance_transform_edt(~mask_inside, return_indices=True)
        for f in fields:
            arr3 = vals[f].reshape((n_grid, n_grid, n_grid), order='F')
            vals[f] = arr3[inds[0], inds[1], inds[2]].ravel(order='F')
    if clip_to_data:
        for f in fields:
            lo = float(data['fields'][f].min())
            hi = float(data['fields'][f].max())
            vals[f] = np.clip(vals[f], lo, hi)
    grid = pv.ImageData(dimensions=(n_grid, n_grid, n_grid),
                        spacing=(2.0 * R / (n_grid - 1),) * 3,
                        origin=(-R, -R, -R))
    for f in fields:
        grid.point_data[f] = vals[f]
    ranges = {f: (float(vals[f].min()), float(vals[f].max())) for f in fields}
    source_ranges = {f: (float(data['fields'][f].min()), float(data['fields'][f].max())) for f in fields}
    return {
        'grid': grid,
        'radius': R,
        'n': n_grid,
        'coords': coords,
        'fields_list': list(fields),
        'ranges': ranges,
        'source_ranges': source_ranges,
        'data': data,
    }


def grid_array(recon, field):
    n = recon['n']
    return np.asarray(recon['grid'][field], dtype=np.float64).reshape((n, n, n), order='F')


def sample_field(data, field, query_points, k=24, h=0.06, radius=None):
    points = data['points']
    R = float(radius if radius is not None else data['radius'])
    tree = cKDTree(points / R)
    q = np.asarray(query_points, dtype=np.float64).reshape(-1, 3) / R
    d, idx = tree.query(q, k=k, workers=-1)
    w = np.exp(-(d / h) ** 2)
    ws = np.maximum(w.sum(axis=1), 1e-12)
    arr = data['fields'][field]
    return (w * arr[idx]).sum(axis=1) / ws


# ---------------------------------------------------------------------------
# Geometry helpers
# ---------------------------------------------------------------------------
def make_icosahedron(center=(0.0, 0.0, 0.0), radius=1.0):
    phi = (1.0 + np.sqrt(5.0)) / 2.0
    base = np.array([
        (0, 1, phi), (0, -1, phi), (0, 1, -phi), (0, -1, -phi),
        (1, phi, 0), (-1, phi, 0), (1, -phi, 0), (-1, -phi, 0),
        (phi, 0, 1), (-phi, 0, 1), (phi, 0, -1), (-phi, 0, -1),
    ], dtype=np.float64)
    base /= np.linalg.norm(base[0])
    verts = base * radius + np.asarray(center, dtype=np.float64)
    edges = []
    for i in range(12):
        for j in range(i + 1, 12):
            if np.linalg.norm(verts[i] - verts[j]) < 1.2 * radius:
                edges.append((i, j))
    lines = []
    for i, j in edges:
        lines.extend([2, i, j])
    poly = pv.PolyData(verts, lines=np.asarray(lines, dtype=np.int64))
    return poly


def add_cage(pl, theme, radius, center=(0.0, 0.0, 0.0), alpha_scale=1.0, tube_scale=1.0):
    poly = make_icosahedron(center=center, radius=radius)
    r_core = max(radius * 0.0065 * tube_scale, 0.01)
    if theme['cage_glow_alpha'] > 0:
        glow = poly.tube(radius=r_core * 3.0, n_sides=6)
        pl.add_mesh(glow, color=theme['cage'], opacity=theme['cage_glow_alpha'] * alpha_scale,
                    smooth_shading=True, lighting=True, show_scalar_bar=False)
    tube = poly.tube(radius=r_core, n_sides=6)
    pl.add_mesh(tube, color=theme['cage'], opacity=theme['cage_alpha'] * alpha_scale,
                smooth_shading=True, lighting=True, specular=0.4, specular_power=20,
                show_scalar_bar=False)
    pts = pv.PolyData(np.asarray(poly.points))
    pl.add_mesh(pts, style='points', color=theme['cage'], point_size=3.2,
                render_points_as_spheres=True, opacity=min(0.55, theme['cage_alpha'] * 1.8),
                lighting=False, show_scalar_bar=False)


def add_point_cloud(pl, theme, points, point_size=3.0, opacity=0.75, color=None,
                    halo=True, halo_scale=3.0, lighting=False):
    color = color or theme['lattice_point']
    poly = pv.PolyData(np.asarray(points, dtype=np.float64))
    if halo:
        pl.add_mesh(poly, style='points', color=color, point_size=point_size * halo_scale,
                    render_points_as_spheres=True, opacity=opacity * 0.13,
                    lighting=False, show_scalar_bar=False)
    pl.add_mesh(poly, style='points', color=color, point_size=point_size,
                render_points_as_spheres=True, opacity=opacity,
                lighting=lighting, show_scalar_bar=False)


def add_lattice_edges(pl, theme, edges, opacity=1.0, line_width=0.75):
    pl.add_mesh(edges, color=theme['lattice_edge'],
                opacity=theme['lattice_edge_alpha'] * opacity,
                line_width=line_width, show_scalar_bar=False)


def clip_octant(mesh, center=(0.0, 0.0, 0.0), radius=1.0):
    cx, cy, cz = center
    bounds = (cx, cx + radius, cy, cy + radius, cz, cz + radius)
    return mesh.clip_box(bounds=bounds, invert=True)


def smooth_mesh(mesh):
    if 'Normals' not in mesh.point_data:
        try:
            mesh = mesh.compute_normals(cell_normals=False, point_normals=True, inplace=False)
        except Exception:
            pass
    return mesh


def add_isosurface(pl, grid, field, level, color, opacity, theme=None,
                   cut_octant=None, pbr=False, metallic=0.0, roughness=0.45,
                   specular=0.45, specular_power=28, clip_sphere_radius=None,
                   inner_only_radius=None):
    mesh = grid.contour([level], scalars=field, progress_bar=False)
    if mesh.n_points == 0:
        return None
    mesh = smooth_mesh(mesh)
    if cut_octant is not None:
        radius = cut_octant
        mesh = clip_octant(mesh, radius=radius)
    if clip_sphere_radius is not None and mesh.n_points:
        sphere = pv.Sphere(radius=clip_sphere_radius, theta_resolution=128,
                           phi_resolution=128)
        mesh = mesh.clip_surface(sphere, invert=True)
    if inner_only_radius is not None and mesh.n_points:
        bodies = mesh.split_bodies()
        keep = []
        for i in range(bodies.n_blocks):
            body = bodies[i]
            if body.n_points == 0:
                continue
            rr = np.linalg.norm(np.asarray(body.points), axis=1)
            if float(rr.max()) <= inner_only_radius:
                keep.append(body)
        if not keep:
            return None
        mesh = keep[0] if len(keep) == 1 else pv.merge(keep, merge_points=False)
    if mesh.n_points == 0:
        return None
    kwargs = dict(color=color, opacity=opacity, smooth_shading=True, lighting=True,
                  show_scalar_bar=False, specular=specular, specular_power=specular_power)
    if pbr:
        kwargs.update(pbr=True, metallic=metallic, roughness=roughness)
    pl.add_mesh(mesh, **kwargs)
    return mesh


# ---------------------------------------------------------------------------
# Slice textures and contours
# ---------------------------------------------------------------------------
def _rgba_from_2d(arr2d, cmap, vmin, vmax, alpha_max, alpha_gamma, alpha_start,
                  signed=True, fade=0.92, flip_y=False):
    h = matplotlib.colors.Normalize(vmin=vmin, vmax=vmax, clip=True)
    data = arr2d.T if not flip_y else arr2d.T[::-1, :]
    rgba = np.asarray(cmap(h(data)))
    if signed:
        weight = np.clip((np.abs(data) - alpha_start) / max(vmax - alpha_start, 1e-12), 0.0, 1.0)
    else:
        weight = np.clip((data - alpha_start) / max(vmax - alpha_start, 1e-12), 0.0, 1.0)
    alpha = alpha_max * (weight ** alpha_gamma)
    rgba[..., 3] = alpha
    rgba[..., :3] = rgba[..., :3]
    return np.clip(rgba, 0.0, 1.0)


def add_slice_plane(pl, recon, field, z_plane, cmap, vmin, vmax, alpha_max=0.55,
                    alpha_gamma=1.0, alpha_start=0.0, signed=False, fade_radius=0.94,
                    size_scale=1.0, flip_y=True, cut_quadrant=None):
    arr = grid_array(recon, field)
    n = recon['n']
    k_mid = n // 2
    arr2d = arr[:, :, k_mid]
    rgba = _rgba_from_2d(arr2d, cmap, vmin, vmax, alpha_max, alpha_gamma, alpha_start,
                         signed=signed, flip_y=flip_y)
    coords = recon['coords'][:, None], recon['coords'][None, :]
    X, Y = np.meshgrid(coords[0].ravel(), coords[1].ravel(), indexing='ij')
    R = recon['radius']
    r = np.sqrt(X ** 2 + Y ** 2) / R
    mask = np.clip((fade_radius - r) / 0.10, 0.0, 1.0)
    if cut_quadrant:
        if cut_quadrant == 'x+':
            mask = mask * (X <= 0)
        elif cut_quadrant == 'y+':
            mask = mask * (Y <= 0)
    rgba[..., 3] = rgba[..., 3] * mask.T if not flip_y else rgba[..., 3] * mask.T[::-1, :]
    img = (rgba * 255.0).astype(np.uint8)
    tex = pv.Texture(img)
    plane = pv.Plane(center=(0.0, 0.0, z_plane), direction=(0.0, 0.0, 1.0),
                     i_size=2.0 * R * size_scale, j_size=2.0 * R * size_scale)
    pl.add_mesh(plane, texture=tex, lighting=False, opacity=1.0, show_scalar_bar=False)


def add_slice_contours(pl, recon, field, z_plane, levels, color, opacity=0.4,
                       line_width=1.0, fade_radius=0.92):
    import matplotlib.pyplot as plt
    arr = grid_array(recon, field)
    arr2d = arr[:, :, recon['n'] // 2]
    coords = recon['coords']
    R = recon['radius']
    segs_all = []
    fig = plt.figure()
    ax = fig.add_subplot(111)
    cs = ax.contour(coords, coords, arr2d.T, levels=levels)
    for coll in cs.allsegs:
        for seg in coll:
            if len(seg) < 2:
                continue
            r = np.sqrt(seg[:, 0] ** 2 + seg[:, 1] ** 2) / R
            keep = r <= fade_radius
            if keep.sum() >= 2:
                seg = seg[keep]
                segs_all.append(seg)
    plt.close(fig)
    if not segs_all:
        return
    pts = []
    lines = []
    offset = 0
    for seg in segs_all:
        n_seg = len(seg)
        pts.append(np.column_stack([seg[:, 0], seg[:, 1], np.full(n_seg, z_plane + 0.015)]))
        lines.append(np.hstack([[n_seg], np.arange(n_seg) + offset]))
        offset += n_seg
    pts = np.vstack(pts)
    lines = np.concatenate(lines).astype(np.int64)
    poly = pv.PolyData(pts, lines=lines)
    pl.add_mesh(poly, color=color, opacity=opacity, line_width=line_width,
                show_scalar_bar=False)


# ---------------------------------------------------------------------------
# Rings and arrows
# ---------------------------------------------------------------------------
def _ring_polydata(radius, z, amp=0.0, angle=0.0, n=240, center=(0.0, 0.0)):
    theta = np.linspace(0.0, 2.0 * np.pi, n)
    r = radius * (1.0 + amp * np.cos(2.0 * (theta - angle)))
    x = center[0] + r * np.cos(theta)
    y = center[1] + r * np.sin(theta)
    pts = np.column_stack([x, y, np.full(n, z)])
    lines = np.hstack([[n], np.arange(n)]).astype(np.int64)
    return pv.PolyData(pts, lines=lines)


def _dashed_circle(radius, z, n_seg=96, dash=0.55, center=(0.0, 0.0)):
    theta = np.linspace(0.0, 2.0 * np.pi, n_seg + 1)
    pts = []
    lines = []
    offset = 0
    for i in range(n_seg):
        if (i % 2) / 2.0 < dash:
            a0, a1 = theta[i], theta[i + 1]
            seg = np.array([
                [center[0] + radius * np.cos(a0), center[1] + radius * np.sin(a0), z],
                [center[0] + radius * np.cos(a1), center[1] + radius * np.sin(a1), z],
            ])
            pts.append(seg)
            lines.append(np.array([2, offset, offset + 1]))
            offset += 2
    pts = np.vstack(pts)
    lines = np.concatenate(lines).astype(np.int64)
    return pv.PolyData(pts, lines=lines)


def add_ring_pair(pl, theme, radius, z_plane, amp=0.22, angle=0.0,
                  ring_color=None, ref_color=None, tube_scale=1.0,
                  show_arc=True):
    ring_color = ring_color or theme['ring_color']
    ref_color = ref_color or theme['ring_ref_color']
    ref = _dashed_circle(radius, z_plane).tube(radius=0.018 * radius * tube_scale, n_sides=6)
    pl.add_mesh(ref, color=ref_color, opacity=0.55, smooth_shading=True,
                lighting=False, show_scalar_bar=False)
    ring = _ring_polydata(radius, z_plane, amp=amp, angle=angle).tube(
        radius=0.034 * radius * tube_scale, n_sides=8)
    pl.add_mesh(ring, color=ring_color, opacity=0.95, smooth_shading=True,
                lighting=True, specular=0.7, specular_power=30, show_scalar_bar=False)
    if not show_arc:
        return radius * 1.22
    arc_t = np.linspace(0.0, np.pi / 4.0, 48)
    arc_r = radius * 1.22
    arc_pts = np.column_stack([arc_r * np.cos(arc_t), arc_r * np.sin(arc_t),
                               np.full_like(arc_t, z_plane + 0.02)])
    arc_lines = np.hstack([[len(arc_t)], np.arange(len(arc_t))]).astype(np.int64)
    arc_poly = pv.PolyData(arc_pts, lines=arc_lines).tube(
        radius=0.016 * radius * tube_scale, n_sides=6)
    pl.add_mesh(arc_poly, color=ring_color, opacity=0.85, lighting=False,
                show_scalar_bar=False)
    return arc_r


def fibonacci_sphere(n):
    i = np.arange(n, dtype=np.float64) + 0.5
    phi = np.arccos(1.0 - 2.0 * i / n)
    theta = np.pi * (1.0 + np.sqrt(5.0)) * i
    x = np.sin(phi) * np.cos(theta)
    y = np.sin(phi) * np.sin(theta)
    z = np.cos(phi)
    return np.column_stack([x, y, z])


def add_hedgehog_arrows(pl, theme, data, radius_shell, n_arrows=48, cut_octant=True,
                        length_scale=1.0, k=24, h=0.06, field='higgs_norm',
                        view_direction=None):
    dirs = fibonacci_sphere(n_arrows)
    if cut_octant:
        keep = ~((dirs[:, 0] > 0) & (dirs[:, 1] > 0) & (dirs[:, 2] > 0))
        dirs = dirs[keep]
    bases = dirs * radius_shell
    vals = sample_field(data, field, bases, k=k, h=h)
    vmax = max(float(np.max(data['fields'][field])), 1e-12)
    lengths = length_scale * np.clip(vals / vmax, 0.05, 1.0) + 0.35 * length_scale
    meshes = []
    for base, d, ln in zip(bases, dirs, lengths):
        arrow = pv.Arrow(start=base, direction=d, scale=ln, tip_length=0.26,
                         tip_radius=0.11, shaft_radius=0.032, tip_resolution=12,
                         shaft_resolution=10)
        meshes.append(arrow)
    if view_direction is not None:
        vd = np.asarray(view_direction, dtype=np.float64)
        vd = vd / max(np.linalg.norm(vd), 1e-12)
        dots = dirs @ vd
        near = [m for m, d in zip(meshes, dots) if d >= 0.0]
        far = [m for m, d in zip(meshes, dots) if d < 0.0]
        groups = [(near, 1.0), (far, 0.32)]
    else:
        groups = [(meshes, 1.0)]
    out = None
    for group, op in groups:
        if not group:
            continue
        merged = pv.merge(group, merge_points=False)
        pl.add_mesh(merged, color=theme['arrow_color'], opacity=op,
                    smooth_shading=True, show_scalar_bar=False, lighting=True,
                    specular=0.85, specular_power=30)
        out = merged
    return out


# ---------------------------------------------------------------------------
# Volume rendering
# ---------------------------------------------------------------------------
def add_volume_layer(pl, recon, field, cmap, clim, opacity_values,
                     cut_octant=None, shade=True, blending='composite',
                     ambient=0.25, diffuse=0.85, specular=0.25,
                     mask_radius=None):
    if not isinstance(cmap, str):
        from matplotlib.colors import to_hex
        cmap = [to_hex(cmap(t)) for t in np.linspace(0.0, 1.0, 64)]
    arr = grid_array(recon, field).copy()
    n = recon['n']
    if cut_octant is not None:
        coords = recon['coords']
        mask = ((coords[:, None, None] > 0) & (coords[None, :, None] > 0) &
                (coords[None, None, :] > 0))
        arr[mask] = clim[0]
    if mask_radius is not None:
        coords = recon['coords']
        X, Y, Z = np.meshgrid(coords, coords, coords, indexing='ij')
        arr[(X * X + Y * Y + Z * Z) > mask_radius * mask_radius] = clim[0]
    grid = pv.ImageData(dimensions=recon['grid'].dimensions,
                        spacing=recon['grid'].spacing, origin=recon['grid'].origin)
    grid.point_data[field] = arr.flatten(order='F')
    op = np.asarray(opacity_values, dtype=np.float64)
    if len(op) == 256:
        op = op[:128]
    op = np.clip(op, 0.0, 1.0)
    actor = pl.add_volume(grid, scalars=field, cmap=cmap, clim=clim, opacity=op,
                          show_scalar_bar=False, shade=shade, blending=blending,
                          ambient=ambient, diffuse=diffuse, specular=specular)
    return actor


# ---------------------------------------------------------------------------
# Lights, camera, orientation
# ---------------------------------------------------------------------------
def camera_direction(elev, azim):
    el = np.deg2rad(elev)
    az = np.deg2rad(azim)
    return np.array([np.cos(el) * np.cos(az), np.cos(el) * np.sin(az), np.sin(el)])


def configure_camera(pl, center, radius, elev, azim, parallel_scale_factor=1.5,
                     up=(0.0, 0.0, 1.0), window_center=None):
    d = camera_direction(elev, azim)
    center = np.asarray(center, dtype=np.float64)
    pos = center + d * radius * 4.0
    pl.camera.enable_parallel_projection()
    pl.camera.position = tuple(pos)
    pl.camera.focal_point = tuple(center)
    pl.camera.up = tuple(up)
    pl.camera.parallel_scale = radius * parallel_scale_factor
    pl.camera.clipping_range = (0.01, radius * 25.0)
    if window_center is not None:
        try:
            pl.camera.SetWindowCenter(float(window_center[0]), float(window_center[1]))
        except Exception:
            pass
    right = np.cross(-d, np.asarray(up, dtype=np.float64))
    right /= max(np.linalg.norm(right), 1e-12)
    true_up = np.cross(right, -d)
    return {'center': center, 'direction': d, 'right': right, 'up': true_up,
            'parallel_scale': radius * parallel_scale_factor}


def add_three_point_lights(pl, theme, center, radius, basis):
    pl.remove_all_lights()
    center = np.asarray(center, dtype=np.float64)
    fwd = -basis['direction']
    right = basis['right']
    up = basis['up']
    R = radius
    key = pv.Light(position=tuple(center - fwd * 2.6 * R + right * 2.0 * R + up * 2.6 * R),
                   focal_point=tuple(center), color=(1.0, 0.95, 0.86), intensity=1.15)
    fill = pv.Light(position=tuple(center - fwd * 2.2 * R - right * 2.8 * R + up * 0.35 * R),
                    focal_point=tuple(center), color=(0.58, 0.74, 1.0), intensity=0.48)
    rim = pv.Light(position=tuple(center + fwd * 2.6 * R + right * 1.3 * R + up * 2.0 * R),
                   focal_point=tuple(center), color=(0.82, 0.92, 1.0), intensity=0.9)
    for light in (key, fill, rim):
        light.positional = False
        pl.add_light(light)


def camera_basis_from_direction(direction, up):
    fwd = -np.asarray(direction, dtype=np.float64)
    fwd /= max(np.linalg.norm(fwd), 1e-12)
    up = np.asarray(up, dtype=np.float64)
    right = np.cross(fwd, up)
    right /= max(np.linalg.norm(right), 1e-12)
    true_up = np.cross(right, fwd)
    true_up /= max(np.linalg.norm(true_up), 1e-12)
    return right, true_up, fwd


def project_to_pixels(point, camera_info, size):
    W, H = size
    center = np.asarray(camera_info['center'], dtype=np.float64)
    d = np.asarray(camera_info['direction'], dtype=np.float64)
    right, true_up, fwd = camera_basis_from_direction(d, camera_info['up'])
    rel = np.asarray(point, dtype=np.float64) - center
    aspect = W / float(H)
    ps = camera_info['parallel_scale']
    xn = float(np.dot(rel, right)) / (ps * aspect)
    yn = float(np.dot(rel, true_up)) / ps
    return ((xn * 0.5 + 0.5) * W, (0.5 - yn * 0.5) * H)


# ---------------------------------------------------------------------------
# Post-processing and compositing
# ---------------------------------------------------------------------------
def _hex_to_rgb(h):
    h = h.lstrip('#')
    return np.array([int(h[i:i + 2], 16) for i in (0, 2, 4)], dtype=np.float64)


def make_background(W, H, theme):
    if theme['name'] == 'light':
        return np.full((H, W, 3), 255, dtype=np.uint8)
    yy, xx = np.mgrid[0:H, 0:W].astype(np.float64)
    x = (xx / max(W - 1, 1) - 0.50) / 0.56
    y = (yy / max(H - 1, 1) - 0.47) / 0.60
    r = np.clip(np.sqrt(x * x + y * y), 0.0, 1.0)
    inner = _hex_to_rgb(theme['bg_inner'])
    outer = _hex_to_rgb(theme['bg_outer'])
    img = inner[None, None, :] * (1.0 - r[..., None]) + outer[None, None, :] * r[..., None]
    return np.clip(img, 0, 255).astype(np.uint8)


def apply_post(base_rgb, theme):
    arr = np.asarray(base_rgb, dtype=np.float32) / 255.0
    H, W = arr.shape[:2]
    if theme.get('bloom', False):
        lum = 0.2126 * arr[..., 0] + 0.7152 * arr[..., 1] + 0.0722 * arr[..., 2]
        thr = theme['bloom_threshold']
        mask = np.clip((lum - thr) / max(1.0 - thr, 1e-6), 0.0, 1.0) ** 1.5
        src = arr * mask[..., None]
        tight = gaussian_filter(src, sigma=(6.0, 6.0, 0.0))
        wide = gaussian_filter(src, sigma=(18.0, 18.0, 0.0))
        glow = 0.64 * tight + 0.36 * wide
        glow = np.clip(glow * theme['bloom_gain'], 0.0, 1.0)
        arr = 1.0 - (1.0 - arr) * (1.0 - glow)
    v = theme.get('vignette', 0.0)
    if v > 0:
        yy, xx = np.mgrid[0:H, 0:W].astype(np.float32)
        x = (xx / max(W - 1, 1) - 0.5) / 0.56
        y = (yy / max(H - 1, 1) - 0.47) / 0.60
        r = np.clip(np.sqrt(x * x + y * y), 0.0, 1.0)
        arr = arr * (1.0 - v * r[..., None] ** 2)
    return np.clip(arr * 255.0, 0, 255).astype(np.uint8)


def render_hud(size, theme_name, draw_func):
    W, H = size
    dpi = 100.0
    fig = Figure(figsize=(W / dpi, H / dpi), dpi=dpi)
    fig.patch.set_alpha(0.0)
    canvas = FigureCanvasAgg(fig)
    ax = fig.add_axes([0.0, 0.0, 1.0, 1.0])
    ax.set_xlim(0, W)
    ax.set_ylim(H, 0)
    ax.axis('off')
    ax.patch.set_alpha(0.0)
    draw_func(ax, W, H, THEMES[theme_name], dpi)
    canvas.draw()
    arr = np.asarray(canvas.buffer_rgba()).copy()
    return Image.fromarray(arr)


def finalize_render(fg_rgba, size, theme_name, hud_draw, out_path):
    W, H = size
    theme = THEMES[theme_name]
    fg = Image.fromarray(fg_rgba)
    if fg.mode != 'RGBA':
        fg = fg.convert('RGBA')
    if fg.size != (W, H):
        fg = fg.resize((W, H), Image.LANCZOS)
    bg = Image.fromarray(make_background(W, H, theme)).convert('RGBA')
    base = Image.alpha_composite(bg, fg).convert('RGB')
    base = Image.fromarray(apply_post(np.asarray(base), theme))
    hud = render_hud((W, H), theme_name, hud_draw)
    out = Image.alpha_composite(base.convert('RGBA'), hud).convert('RGB')
    out_path = Path(out_path)
    out_path.parent.mkdir(parents=True, exist_ok=True)
    out.save(out_path, optimize=True)
    return out_path


# ---------------------------------------------------------------------------
# HUD primitives
# ---------------------------------------------------------------------------
def _pt(px, dpi=100.0):
    return px * 72.0 / dpi


def hud_text(ax, x, y, s, px, color, dpi=100.0, weight='normal', family='Avenir Next',
             alpha=1.0, ha='left', va='top', zorder=10):
    ax.text(x, y, s, fontsize=_pt(px, dpi), color=color, fontweight=weight,
            fontfamily=family, alpha=alpha, ha=ha, va=va, zorder=zorder)


def hud_colorbar(ax, x, y, w, h, cmap, vmin, vmax, ticks, title, theme,
                 dpi=100.0, title_size=17, tick_size=15, tick_fmt='{:.3g}',
                 title_side='above'):
    grad = np.linspace(0.0, 1.0, 256)
    rgba = cmap(grad)
    img = rgba.reshape(256, 1, 4)
    ax.imshow(img, extent=(x, x + w, y + h, y), origin='lower',
              interpolation='bilinear', aspect='auto', zorder=5)
    ax.plot([x, x + w, x + w, x, x], [y, y, y + h, y + h, y],
            color=theme['line'], lw=0.7, alpha=0.5, zorder=6)
    if title:
        if title_side == 'above':
            hud_text(ax, x, y - title_size - 26, title, title_size, theme['text'],
                     dpi=dpi, alpha=0.92)
        else:
            hud_text(ax, x + w + 58, y - 26, title, title_size, theme['text'], dpi=dpi, alpha=0.92)
    for tick in ticks:
        frac = (tick - vmin) / max(vmax - vmin, 1e-12)
        frac = float(np.clip(frac, 0.0, 1.0))
        yt = y + h * (1.0 - frac)
        ax.plot([x + w, x + w + 6], [yt, yt], color=theme['line'], lw=0.8,
                alpha=0.65, zorder=6)
        label = tick_fmt.format(tick)
        hud_text(ax, x + w + 11, yt, label, tick_size, theme['text_muted'], dpi=dpi,
                 va='center', alpha=0.95)


def hud_trihedron(ax, x, y, length, camera_info, theme, dpi=100.0):
    right, true_up, fwd = camera_basis_from_direction(camera_info['direction'], camera_info['up'])
    axes = [
        (np.array([1.0, 0.0, 0.0]), 'x', theme['axis_x']),
        (np.array([0.0, 1.0, 0.0]), 'y', theme['axis_y']),
        (np.array([0.0, 0.0, 1.0]), 'z', theme['axis_z']),
    ]
    for vec, label, color in axes:
        sx = float(np.dot(vec, right))
        sy = float(np.dot(vec, true_up))
        ex = x + sx * length
        ey = y - sy * length
        ax.annotate('', xy=(ex, ey), xytext=(x, y),
                    arrowprops=dict(arrowstyle='-|>', color=color, lw=1.5,
                                    shrinkA=0, shrinkB=0, mutation_scale=10),
                    zorder=12)
        lx = x + sx * (length + 19)
        ly = y - sy * (length + 19)
        hud_text(ax, lx, ly, label, 18, color, dpi=dpi, ha='center', va='center',
                 alpha=0.95)
    ax.scatter([x], [y], s=9, color=theme['text_muted'], zorder=13, alpha=0.8)


def hud_scale_bar(ax, x, y, length_px, label, theme, dpi=100.0):
    ax.plot([x, x + length_px], [y, y], color=theme['text_muted'], lw=1.5,
            alpha=0.85, zorder=12, solid_capstyle='butt')
    for xx in (x, x + length_px):
        ax.plot([xx, xx], [y - 6, y + 6], color=theme['text_muted'], lw=1.2,
                alpha=0.85, zorder=12)
    hud_text(ax, x + length_px / 2.0, y - 14, label, 16, theme['text_muted'],
             dpi=dpi, family='Menlo', ha='center', va='bottom', alpha=0.92)


def pick_scale_length(pixels_per_unit, target_px=150.0):
    candidates = [0.1, 0.2, 0.5, 1.0, 2.0, 5.0, 10.0, 20.0, 50.0]
    good = [c for c in candidates if c * pixels_per_unit <= target_px * 1.35]
    length = max(good) if good else candidates[0]
    return length, length * pixels_per_unit


def make_plotter(size, theme, scale=1.0, ssaa=True, ssao=True, depth_peeling=True):
    W, H = size
    pl = pv.Plotter(off_screen=True, window_size=(int(round(W * scale)), int(round(H * scale))))
    pl.set_background(theme['bg_inner'])
    if ssaa:
        try:
            pl.enable_anti_aliasing('ssaa')
        except Exception:
            pass
    if ssao:
        try:
            pl.enable_ssao()
        except Exception:
            pass
    if depth_peeling:
        try:
            pl.enable_depth_peeling(number_of_peels=8, occlusion_ratio=0.0)
        except Exception:
            pass
    return pl


def capture_layer(pl, target_size, scale):
    img = pl.screenshot(transparent_background=True, return_img=True)
    pl.close()
    if img.ndim == 3 and img.shape[-1] == 3:
        rgba = np.dstack([img, np.full(img.shape[:2], 255, dtype=np.uint8)])
    else:
        rgba = img
    im = Image.fromarray(rgba)
    if im.size != target_size:
        im = im.resize(target_size, Image.LANCZOS)
    return np.asarray(im)


def save_contact_sheet(paths, out_path, cols=2, thumb_w=800):
    ims = [Image.open(p).convert('RGB') for p in paths]
    if not ims:
        return
    ratio = thumb_w / ims[0].width
    th = int(round(ims[0].height * ratio))
    rows = (len(ims) + cols - 1) // cols
    sheet = Image.new('RGB', (cols * thumb_w, rows * th), (22, 22, 24))
    for i, im in enumerate(ims):
        im = im.resize((thumb_w, th), Image.LANCZOS)
        sheet.paste(im, ((i % cols) * thumb_w, (i // cols) * th))
    sheet.save(out_path, optimize=True)
    return out_path


def _cmap_colors(cmap, n=64):
    if isinstance(cmap, str):
        return cmap
    from matplotlib.colors import to_hex
    return [to_hex(cmap(t)) for t in np.linspace(0.0, 1.0, n)]


def add_cut_faces_scalar(pl, recon, field, radius, cmap, clim, opacity=0.55,
                         face_normals=('x', 'y', 'z'), sphere_radius=None):
    grid = recon['grid']
    colors = _cmap_colors(cmap)
    if sphere_radius is None:
        sphere_radius = radius
    sphere = pv.Sphere(radius=sphere_radius + 0.001, theta_resolution=128,
                       phi_resolution=128)
    bounds_map = {
        'x': (-0.05, 0.05, 0.0, radius, 0.0, radius),
        'y': (0.0, radius, -0.05, 0.05, 0.0, radius),
        'z': (0.0, radius, 0.0, radius, -0.05, 0.05),
    }
    for normal in face_normals:
        sl = grid.slice(normal=normal, origin=(0.0, 0.0, 0.0))
        if sl.n_points == 0:
            continue
        sl = sl.clip_surface(sphere, invert=True)
        sl = sl.clip_box(bounds=bounds_map[normal], invert=False)
        if sl.n_points:
            pl.add_mesh(sl, scalars=field, cmap=colors, clim=clim,
                        opacity=opacity, lighting=False, show_scalar_bar=False)


def add_cut_face_contours(pl, recon, field, radius, levels, color,
                          opacity=0.45, line_width=1.1,
                          face_normals=('x', 'y', 'z')):
    import matplotlib.pyplot as plt
    coords = recon['coords']
    arr = grid_array(recon, field)
    k = recon['n'] // 2
    slices = {
        'x': (arr[k, :, :], lambda u, v: (np.full_like(u, 0.012), u, v)),
        'y': (arr[:, k, :], lambda u, v: (u, np.full_like(u, 0.012), v)),
        'z': (arr[:, :, k], lambda u, v: (u, v, np.full_like(u, 0.012))),
    }
    for normal in face_normals:
        arr2d, maker = slices[normal]
        fig = plt.figure()
        ax = fig.add_subplot(111)
        cs = ax.contour(coords, coords, arr2d.T, levels=levels)
        segs_all = []
        for coll in cs.allsegs:
            for seg in coll:
                if len(seg) < 2:
                    continue
                u, v = seg[:, 0], seg[:, 1]
                ok = (u >= 0) & (v >= 0) & (np.sqrt(u * u + v * v) <= radius)
                idx = np.flatnonzero(ok)
                if len(idx) == 0:
                    continue
                splits = np.where(np.diff(idx) > 1)[0] + 1
                for chunk in np.split(idx, splits):
                    if len(chunk) >= 2:
                        segs_all.append(seg[chunk])
        plt.close(fig)
        if not segs_all:
            continue
        pts = []
        lines = []
        offset = 0
        for seg in segs_all:
            u, v = seg[:, 0], seg[:, 1]
            p = maker(u, v)
            p3 = np.column_stack([p[0], p[1], p[2]])
            pts.append(p3)
            lines.append(np.hstack([[len(seg)], np.arange(len(seg)) + offset]))
            offset += len(seg)
        pts = np.vstack(pts)
        lines = np.concatenate(lines).astype(np.int64)
        poly = pv.PolyData(pts, lines=lines)
        pl.add_mesh(poly, color=color, opacity=opacity, line_width=line_width,
                    show_scalar_bar=False)


def add_warped_metric_floor(pl, recon, field, z_base, warp_depth, cmap, vmin, vmax,
                            deeper='low', disk_radius=None, n_radial=56,
                            n_theta=144, alpha=1.0, grid_color='#DCEBFA',
                            grid_opacity=0.30, n_spokes=12, n_rings=6,
                            contour_levels=None, contour_color='#DCEBFA',
                            contour_opacity=0.45, contour_width=1.1,
                            offset=0.02, smooth=True, smooth_sigma=1.8):
    import matplotlib.pyplot as plt
    coords = recon['coords']
    arr = grid_array(recon, field)
    k_mid = recon['n'] // 2
    arr2d = arr[:, :, k_mid]
    if smooth_sigma and smooth_sigma > 0:
        arr2d = gaussian_filter(arr2d, sigma=smooth_sigma)
    interp = RegularGridInterpolator((coords, coords), arr2d,
                                     bounds_error=False, fill_value=None)
    R_disk = disk_radius if disk_radius is not None else recon['radius'] * 0.92

    def depth_vals(vals):
        norm = np.clip((vals - vmin) / max(vmax - vmin, 1e-12), 0.0, 1.0)
        return norm if deeper == 'high' else (1.0 - norm)

    theta = np.linspace(0.0, 2.0 * np.pi, n_theta + 1, endpoint=True)
    rr = np.linspace(0.0, R_disk, n_radial)
    T, Rr = np.meshgrid(theta, rr, indexing='ij')
    X = Rr * np.cos(T)
    Y = Rr * np.sin(T)
    Z = np.zeros_like(X)
    sg = pv.StructuredGrid(X, Y, Z)
    xy = np.asarray(sg.points)[:, :2].astype(np.float64)
    vals = interp(xy)
    zz = z_base - warp_depth * depth_vals(vals)
    sg.points = np.column_stack([xy[:, 0], xy[:, 1], zz])
    sg.point_data[field] = vals
    pl.add_mesh(sg, scalars=field, cmap=_cmap_colors(cmap), clim=(vmin, vmax),
                opacity=alpha, smooth_shading=smooth, lighting=True,
                specular=0.35, specular_power=20, show_scalar_bar=False)
    if grid_opacity > 0:
        th_line = np.linspace(0.0, 2.0 * np.pi, 200)
        for frac in np.linspace(0.16, 0.92, n_rings):
            rr_l = R_disk * frac
            xy_l = np.column_stack([rr_l * np.cos(th_line), rr_l * np.sin(th_line)])
            v_l = interp(xy_l)
            z_l = z_base - warp_depth * depth_vals(v_l) + offset
            pts_l = np.column_stack([xy_l, z_l])
            lines_l = np.hstack([[len(pts_l)], np.arange(len(pts_l))]).astype(np.int64)
            poly = pv.PolyData(pts_l, lines=lines_l)
            pl.add_mesh(poly, color=grid_color, opacity=grid_opacity,
                        line_width=0.9, show_scalar_bar=False)
        r_line = np.linspace(0.08 * R_disk, R_disk, 80)
        for k in range(n_spokes):
            th_k = 2.0 * np.pi * k / n_spokes
            xy_l = np.column_stack([r_line * np.cos(th_k), r_line * np.sin(th_k)])
            v_l = interp(xy_l)
            z_l = z_base - warp_depth * depth_vals(v_l) + offset
            pts_l = np.column_stack([xy_l, z_l])
            lines_l = np.hstack([[len(pts_l)], np.arange(len(pts_l))]).astype(np.int64)
            poly = pv.PolyData(pts_l, lines=lines_l)
            pl.add_mesh(poly, color=grid_color, opacity=grid_opacity,
                        line_width=0.9, show_scalar_bar=False)
    if contour_levels is None:
        lo, hi = float(min(vmin, vmax)), float(max(vmin, vmax))
        contour_levels = np.linspace(lo + 0.12 * (hi - lo), hi - 0.12 * (hi - lo), 5)
    fig = plt.figure()
    ax = fig.add_subplot(111)
    cs = ax.contour(coords, coords, arr2d.T, levels=contour_levels)
    segs_all = []
    for coll in cs.allsegs:
        for seg in coll:
            if len(seg) >= 2:
                rr_seg = np.sqrt(seg[:, 0] ** 2 + seg[:, 1] ** 2)
                seg = seg[rr_seg <= R_disk * 0.985]
                if len(seg) >= 2:
                    segs_all.append(seg)
    plt.close(fig)
    if segs_all:
        pts = []
        lines = []
        off = 0
        for seg in segs_all:
            v_s = interp(seg)
            z_s = z_base - warp_depth * depth_vals(v_s) + offset
            p3 = np.column_stack([seg, z_s])
            pts.append(p3)
            lines.append(np.hstack([[len(seg)], np.arange(len(seg)) + off]))
            off += len(seg)
        pts = np.vstack(pts)
        lines = np.concatenate(lines).astype(np.int64)
        poly = pv.PolyData(pts, lines=lines)
        pl.add_mesh(poly, color=contour_color, opacity=contour_opacity,
                    line_width=contour_width, show_scalar_bar=False)
    return sg


def add_radial_field_lines(pl, center, r_inner, r_outer, n_lines=12,
                           color='#8CE3FF', opacity=0.35, line_width=1.1,
                           directions=None, tube_radius=None):
    center = np.asarray(center, dtype=np.float64)
    if directions is None:
        if n_lines == 12:
            ico = make_icosahedron(center=(0.0, 0.0, 0.0), radius=1.0)
            dirs = np.asarray(ico.points, dtype=np.float64)
            dirs /= np.linalg.norm(dirs, axis=1)[:, None]
        else:
            dirs = fibonacci_sphere(n_lines)
    else:
        dirs = np.asarray(directions, dtype=np.float64)
        dirs = dirs / np.linalg.norm(dirs, axis=1)[:, None]
    starts = center[None, :] + dirs * r_inner
    ends = center[None, :] + dirs * r_outer
    pts = np.vstack([starts, ends])
    lines = []
    for i in range(len(dirs)):
        lines.extend([2, i, i + len(dirs)])
    poly = pv.PolyData(pts, lines=np.asarray(lines, dtype=np.int64))
    if tube_radius:
        poly = poly.tube(radius=tube_radius, n_sides=6)
        pl.add_mesh(poly, color=color, opacity=opacity, smooth_shading=True,
                    lighting=True, show_scalar_bar=False)
    else:
        pl.add_mesh(poly, color=color, opacity=opacity, line_width=line_width,
                    show_scalar_bar=False)
    return poly


def add_dashed_line(pl, start, end, color, opacity=0.45, line_width=1.1,
                    n_dashes=36, duty=0.55, tube_radius=None):
    p0 = np.asarray(start, dtype=np.float64)
    p1 = np.asarray(end, dtype=np.float64)
    vec = p1 - p0
    pts = []
    lines = []
    off = 0
    for i in range(n_dashes):
        t0 = float(i) / n_dashes
        t1 = min(t0 + duty / n_dashes, 1.0)
        a = p0 + vec * t0
        b = p0 + vec * t1
        pts.append(np.vstack([a, b]))
        lines.append(np.array([2, off, off + 1]))
        off += 2
    pts = np.vstack(pts)
    lines = np.concatenate(lines).astype(np.int64)
    poly = pv.PolyData(pts, lines=lines)
    if tube_radius:
        poly = poly.tube(radius=tube_radius, n_sides=6)
        pl.add_mesh(poly, color=color, opacity=opacity, smooth_shading=True,
                    lighting=False, show_scalar_bar=False)
    else:
        pl.add_mesh(poly, color=color, opacity=opacity, line_width=line_width,
                    show_scalar_bar=False)
    return poly


def foreground_top_y(fg_rgba, alpha_threshold=8):
    alpha = np.asarray(fg_rgba)[..., 3]
    ys, xs = np.where(alpha > alpha_threshold)
    if len(ys) == 0:
        return None
    return int(ys.min())
