#!/usr/bin/env bash
# Phase F: build the zero-dependency Lean 4 project and verify every Rust anchor 1-to-1.
set -euo pipefail
cd "$(dirname "$0")/.."
ROOT="$(pwd)"
LEAN_HOME="${ELAN_HOME:-}"
if [[ -z "$LEAN_HOME" ]]; then
  if [[ -d "$HOME/.elan" ]]; then
    LEAN_HOME="$HOME/.elan"
  elif [[ -d "$ROOT/../.lean/elan" ]]; then
    LEAN_HOME="$ROOT/../.lean/elan"
  else
    LEAN_HOME="$HOME/.elan"
  fi
fi
export ELAN_HOME="$LEAN_HOME"
if ! command -v lake >/dev/null 2>&1; then
  export PATH="$LEAN_HOME/bin:$PATH"
fi
if ! command -v lake >/dev/null 2>&1; then
  echo "check_lean_anchors: lake not found (set ELAN_HOME)" >&2
  exit 2
fi
echo "[lean] toolchain: $(lean --version | head -1)"
BUILD_LOG="${TMPDIR:-/tmp}/e8sim-lean-build.log"
(cd lean && lake build) > "$BUILD_LOG" 2>&1 || { cat "$BUILD_LOG"; echo "check_lean_anchors: lake build FAILED" >&2; exit 1; }
if grep -Eiq 'warning:|error:' "$BUILD_LOG"; then
  grep -Ei 'warning:|error:' "$BUILD_LOG" || true
  echo "check_lean_anchors: build emitted warnings/errors" >&2
  exit 1
fi
python3 - "$ROOT" <<'PY'
import re, sys, pathlib
root = pathlib.Path(sys.argv[1])
lean_dir = root / "lean" / "E8Simulator"
mods = ["HarmonicTower", "ChiralHalving", "PisotPeriodicity", "MetricRuler", "GroupRepresentations", "MonopoleGauge", "QuantumGravity", "ReggeGeometry", "HiggsSinglet", "RadionConformal", "LorentzianChord"]
for mod in mods:
    path = lean_dir / f"{mod}.lean"
    if not path.exists():
        raise SystemExit(f"missing module: {path}")

def strip_comments(text: str) -> str:
    text = re.sub(r"/-.*?-/", "", text, flags=re.S)
    return "\n".join(line.split("--", 1)[0] for line in text.splitlines())

bad = []
for path in sorted(lean_dir.glob("*.lean")):
    code = strip_comments(path.read_text())
    for token in ("sorry", "admit", "axiom", "native_decide", "ofReduceBool", "trustCompiler"):
        if token in code:
            bad.append(f"{path.name}: forbidden token {token}")
if bad:
    raise SystemExit("\n".join(bad))

anchor_re = re.compile(r"//\s*Lean4-Anchor:\s*(E8Simulator\.([A-Za-z0-9_]+)\.([A-Za-z0-9_]+))")
anchors = []
for path in sorted((root / "crates").rglob("*.rs")):
    for line in path.read_text().splitlines():
        match = anchor_re.search(line)
        if match:
            anchors.append((path.relative_to(root), match.group(1), match.group(2), match.group(3)))
if len(anchors) < 12:
    raise SystemExit(f"only {len(anchors)} Lean4-Anchor tags (need >= 12)")
used = set()
for src, full, module, theorem in anchors:
    used.add(module)
    module_path = lean_dir / f"{module}.lean"
    if not module_path.exists():
        raise SystemExit(f"{src}: unknown module {module}")
    code = strip_comments(module_path.read_text())
    if not re.search(rf"\b(?:theorem|lemma)\s+{re.escape(theorem)}\b", code):
        raise SystemExit(f"{src}: missing declaration {full}")
    print(f"  ANCHOR OK  {src} -> {full}")
missing = [m for m in mods if m not in used]
if missing:
    raise SystemExit(f"anchors do not cover modules: {missing}")

entry = (root / "lean" / "E8Simulator.lean").read_text()
for mod in mods:
    if not re.search(rf"\bimport\s+E8Simulator\.{mod}\b", entry):
        raise SystemExit(f"E8Simulator.lean must import E8Simulator.{mod}")
print(f"  LEAN OK  {len(mods)} modules, {len(anchors)} anchors, 0 sorry/admit/axiom/native_decide")
PY
# Machine-check that no proof depends on sorryAx / ofReduceBool / trustCompiler.
AXIOM_FILE="lean/CheckAxioms.lean"
cat > "$AXIOM_FILE" <<'LEAN'
import E8Simulator
LEAN
python3 - "$ROOT" >> "$AXIOM_FILE" <<'PY'
import re, sys, pathlib
root = pathlib.Path(sys.argv[1])
names = []
for path in sorted((root / "crates").rglob("*.rs")):
    for line in path.read_text().splitlines():
        match = re.search(r"//\s*Lean4-Anchor:\s*(E8Simulator\.[A-Za-z0-9_]+\.[A-Za-z0-9_]+)", line)
        if match:
            names.append(match.group(1))
for name in sorted(set(names)):
    print(f"#print axioms {name}")
PY
AXIOM_LOG="${TMPDIR:-/tmp}/e8sim-lean-axioms.log"
if ! (cd lean && lake env lean CheckAxioms.lean) > "$AXIOM_LOG" 2>&1; then
  cat "$AXIOM_LOG"
  rm -f "$AXIOM_FILE"
  echo "check_lean_anchors: axiom probe failed" >&2
  exit 1
fi
rm -f "$AXIOM_FILE"
if grep -Eq 'sorryAx|ofReduceBool|trustCompiler' "$AXIOM_LOG"; then
  cat "$AXIOM_LOG"
  echo "check_lean_anchors: forbidden axiom dependency detected" >&2
  exit 1
fi
echo "[lean] axiom probe: 0 sorryAx / 0 ofReduceBool / 0 trustCompiler"
echo "check_lean_anchors: PASS"
