#!/usr/bin/env python3
"""e8-simulator 簡易繪圖範本（CSV 由 `sim-cli export --format csv` 產生）。"""
import csv, sys

def main(argv):
    if not argv:
        print("usage: python3 scripts/plot_e8.py <records.csv>"); return 2
    try:
        import matplotlib.pyplot as plt
    except ImportError:
        print("matplotlib not installed; run: python3 -m pip install matplotlib"); return 2
    rows = list(csv.DictReader(open(argv[0], newline="")))
    dsi = [float(r["dsi_amp"]) for r in rows if r["dsi_amp"] not in ("", "nan", "NaN")]
    plt.hist(dsi, bins=40)
    plt.xlabel("dsi_amp"); plt.ylabel("count"); plt.title("e8-simulator dsi_amp")
    plt.tight_layout(); plt.show()
    return 0

if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))