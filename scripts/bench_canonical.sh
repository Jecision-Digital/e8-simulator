#!/usr/bin/env bash
# Canonical multi-suite benchmark (Phase E). Fixed determinism, release build.
set -euo pipefail
export VECLIB_MAXIMUM_THREADS=1
cd "$(dirname "$0")/.."
OUT_DIR="${TMPDIR:-/tmp}/e8sim-bench"
mkdir -p "$OUT_DIR" results/benchmarks
FEATURES=()
if [[ "$(uname -s)" == "Darwin" ]]; then
  FEATURES=(--features sim-search/accel-accelerate)
fi
cargo build --release -p sim-cli "${FEATURES[@]}"
BIN=target/release/sim-cli
RESULTS=()
declare -a KINDS=(c2 c3 m1 g2 g3)
declare -a FILES=(experiments/c2_harmonic_rge.toml experiments/c3_dwave.toml experiments/m1_monopole.toml experiments/g1_g2_tidal.toml experiments/g3_self_gravity.toml)
declare -a LIMITS=(120 300 600 600 900)
if [[ "${1:-}" == "--with-c1" ]]; then
  KINDS=(c1 "${KINDS[@]}")
  FILES=(experiments/c1_smooth_window_v1_1.toml "${FILES[@]}")
  LIMITS=(900 "${LIMITS[@]}")
fi
FAIL=0
for i in "${!KINDS[@]}"; do
  kind="${KINDS[$i]}"; spec="${FILES[$i]}"; limit="${LIMITS[$i]}"
  out="$OUT_DIR/$kind"; rm -rf "$out"
  start=$(python3 -c 'import time; print(int(time.time()*1000))')
  if ! "$BIN" run --spec "$spec" --out-dir "$out" > "$OUT_DIR/$kind.log" 2>&1; then
    echo "BENCH FAIL: $kind run failed (see $OUT_DIR/$kind.log)"
    FAIL=1; continue
  fi
  end=$(python3 -c 'import time; print(int(time.time()*1000))')
  ms=$((end - start))
  sec=$(python3 -c "print(f'{$ms/1000.0:.3f}')")
  if (( ms > limit * 1000 )); then
    echo "BENCH REGRESSION: $kind ${sec}s > ${limit}s"
    FAIL=1
  fi
  RESULTS+=("$kind $sec $limit")
  echo "BENCH $kind = ${sec}s (limit ${limit}s)"
done
python3 - "$OUT_DIR" "${RESULTS[@]}" <<'PY'
import json, sys
out_dir = sys.argv[1]
rows = [line.split() for line in sys.argv[2:]]
payload = {
    "schema": "e8bench/v1",
    "threads": 1,
    "suites": [
        {"kind": k, "wall_seconds": float(s), "limit_seconds": int(l)} for k, s, l in rows
    ],
}
with open("results/benchmarks/canonical_bench.json", "w", encoding="utf-8") as handle:
    json.dump(payload, handle, indent=2, sort_keys=True)
print(json.dumps(payload, indent=2, sort_keys=True))
PY
exit "$FAIL"