# Notebooks

## `e8_visual_audit.ipynb` — VTU & animation visual QA

Executed notebook that audits every stored 3D export in `results/vtu/`:

- Static VTU gallery (12 files, curated physical fields): `c2`, `c3`, `g2`, `g3`, `h1a_star`, `h1b_higgs_core`, `m1`, `m2_hedgehog`, `qg2a_bmv_setup`, `qg2b_gw_wavepacket`, `s1_lightcone_t32`, `w8_fopt_bubble_d6`.
- Monopole wavepacket scattering animation (`m1_scatter.pvd`, 5 frames): two-panel animated GIF with common color scaling across frames, plus a 2x5 contact sheet and motion/decay metrics.
- Automated checks: finite fields, non-constant fields, non-blank rendered images (pixel variance + unique colors), identical coordinates across animation frames, centroid shift and peak decay.

### Run

From the repository root:

```bash
python3 -m pip install numpy matplotlib pillow
jupyter lab notebooks/e8_visual_audit.ipynb
```

Running the notebook regenerates `notebooks/renders/` (PNGs, GIF, contact sheet, and `visual_audit_report.md`). The committed notebook already contains the executed outputs so it can be read without running.

### Notes

- The pre-executed notebook was rendered with a temporary Python environment containing `numpy`, `matplotlib`, `pillow`, `ipykernel`; the notebook itself only needs those standard scientific Python packages.
- Color scaling is adaptive per field: symmetric `RdBu_r` with 2nd/98th percentiles for signed fields, SymLog for heavy-tailed signed fields, `gamma=0.42` power stretch for skewed non-negative fields, log scale with ghosted sub-threshold points for `rho_superpos`, and faint gray background for zero-heavy fields.
