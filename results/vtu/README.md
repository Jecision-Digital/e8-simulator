# Canonical 3D `.vtu` exports

由 `sim-cli run --spec ... --export-vtu` 產生的正典網格（VTK XML ASCII UnstructuredGrid）。

| file | spec | 額外物理場 | V (points) | E (cells) | bytes |
| :--- | :--- | :--- | ---: | ---: | ---: |
| `results/vtu/c2.vtu` | `experiments/c2_harmonic_rge.toml` | 幾何（`star0`/`r_par`） | 645 | 2640 | 204,046 |
| `results/vtu/c3.vtu` | `experiments/c3_dwave.toml` | `d_wave_density`、`d_wave_mode0` | 303 | 1290 | 116,573 |
| `results/vtu/m1.vtu` | `experiments/m1_monopole.toml` | `monopole_gs_density` | 303 | 1290 | 107,021 |
| `results/vtu/g2.vtu` | `experiments/g1_g2_tidal.toml` | `d_wave_density`、`d_wave_mode0`（拉伸 y_par 網格） | 645 | 2640 | 281,195 |
| `results/vtu/g3.vtu` | `experiments/g3_self_gravity.toml` | `prob_density`、`grav_potential`、`adm_psi_c` | 2477 | 10560 | 1,052,770 |

重現（輸出到任意目錄；`mesh.vtu` 即本表檔案）：

```bash
target/release/sim-cli run --spec experiments/c2_harmonic_rge.toml --out-dir /tmp/c2 --export-vtu
target/release/sim-cli run --spec experiments/c3_dwave.toml --out-dir /tmp/c3 --export-vtu
target/release/sim-cli run --spec experiments/m1_monopole.toml --out-dir /tmp/m1 --export-vtu
target/release/sim-cli run --spec experiments/g1_g2_tidal.toml --out-dir /tmp/g2 --export-vtu
target/release/sim-cli run --spec experiments/g3_self_gravity.toml --out-dir /tmp/g3 --export-vtu
```

**口徑照實說明**：`c3` 的 d 場取第一組 `potentials`／第一組 `r_cuts` 的 D6；`m1` 取第一個奇數整數磁荷（正典為 `n_D = 5`）；`g2` 取最大非零 `eps`（全零則用 `0.01`）的物理拉伸 y_par 網格；`g3` 優先取第一個非零 `alpha_pn`（正典 `0.05`）的收斂 Soliton，否則取 `alpha_pn = 0`。
`c2` 目前仍只有幾何場；其餘四類的逐點物理場已寫入。
`m1` 的原點（`r_par = 0`）不在 `kept_vertices` 中，密度精確為 `0.0`；其餘保留頂點以全域索引 `g` 1-to-1 對齊 `dec.vol[g]`。
