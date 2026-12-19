#!/usr/bin/env bash
# E8SIM-1：Zone A 純淨防火牆與治理紅線的六道自動化門禁。
# E8SIM-2 硬化：Gate 4/5 掃描擴及 README.md/scripts 且 Gate 5 不分大小寫、
# Gate 3 唯一開啟者鎖、Gate 6 預設無 feature 測試、Gate 1 忽略 cargo tree 區段標題。
#
# 用法：
#   bash scripts/check_zone_a_zero_dep.sh                 # = --full（六道全跑）
#   bash scripts/check_zone_a_zero_dep.sh --full          # 六道全跑，結尾印 VERIFIED_TREE_SHA
#   bash scripts/check_zone_a_zero_dep.sh --static-only   # Gate 1-5 + fmt（~2-3 s）
#   bash scripts/check_zone_a_zero_dep.sh --only-gate 3   # 只跑指定一道（G2-QA 負向測試用）
#   bash scripts/check_zone_a_zero_dep.sh --delta <base>  # Gate 1-5 + fmt + 受影響 crate 的 clippy/test
# 任一門禁失敗 → exit 1；全綠 → exit 0。
set -euo pipefail

# E8SIM-11 之後：所有 worktree 共用同一份編譯快取（可由外部覆寫）。
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-/tmp/e8sim-target}"

SCRIPT_DIR="$(cd -- "$(dirname -- "$BASH_SOURCE")" && pwd)"
REPO_ROOT="$(cd -- "$SCRIPT_DIR/.." && pwd)"
cd -- "$REPO_ROOT"

ZONE_A_CRATES="sim-core sim-geom sim-fields sim-oracle"

# 文獻紅線掃描範圍（E8SIM-2 硬化：自 crates/ docs/ 擴及 README.md、jira/、scripts/；
# 腳本自身在範圍內，故禁用字面值一律只能以字串拼接形式存在）。
SCAN_PATHS="crates docs README.md scripts"

# Paper 1 禁用字面值：只以字串拼接組合存在於本腳本，不以完整字面值落地。
P1_DOI_1="2470""4950"
P1_DOI_2="2485""0829"
P1_REPO="spin2-master-""birefringence"

# 已停用文獻數值與舊版標記：同樣只以字串拼接組合存在於本腳本。
P5_NUM_1="1.884""e-2"
P5_NUM_2="1.861""e-2"
P5_PAT="paper5"".*v1\\.0"

GATE_FAILURES=0

note_pass() { printf "  PASS  %s\n" "$1"; }
note_fail() { printf "  FAIL  %s\n" "$1"; }
gate_header() { printf "\n== Gate %s: %s ==\n" "$1" "$2"; }
hit_files() { printf "%s\n" "$1" | cut -d: -f1 | sort -u | tr "\n" " "; }

# Gate 1：Zone A 零外部依賴（cargo tree 只允許四個 Zone A crate）。
gate1_zone_a_zero_external_deps() {
  local crate line pkg rest tree
  for crate in $ZONE_A_CRATES; do
    tree=""
    if ! tree="$(cargo tree -p "$crate" --edges normal,dev,build --prefix none 2>/dev/null)"; then
      note_fail "cargo tree failed for $crate"
      return 1
    fi
    while read -r pkg rest; do
      if [ -z "$pkg" ]; then
        continue
      fi
      # cargo tree 於混合邊緣時會輸出以 [ 開頭的區段標題（如 [build-dependencies]），
      # 那不是套件名，防禦性忽略以免未來 Zone A 互加 dev/build 依賴時誤報。
      case "$pkg" in
        \[*) continue ;;
      esac
      case "$pkg" in
        sim-core|sim-geom|sim-fields|sim-oracle) ;;
        *)
          note_fail "crate $crate pulls in non-Zone-A package: $pkg"
          return 1
          ;;
      esac
    done <<< "$tree"
    note_pass "$crate dependency tree contains only Zone A crates"
  done
  return 0
}

# Gate 2：四個 Zone A crate 的 src/lib.rs 首行必須是 forbid(unsafe_code)。
gate2_forbid_unsafe() {
  local crate lib first
  for crate in $ZONE_A_CRATES; do
    lib="crates/$crate/src/lib.rs"
    if [ ! -f "$lib" ]; then
      note_fail "missing $lib"
      return 1
    fi
    first="$(head -n 1 "$lib")"
    if [ "$first" != '#![forbid(unsafe_code)]' ]; then
      note_fail "$lib first line is not #![forbid(unsafe_code)]"
      return 1
    fi
    note_pass "$lib first line is #![forbid(unsafe_code)]"
  done
  return 0
}

# Gate 3：真・盲測編譯期隔離（manifest、識別字、獨立 cargo check 三重鎖）。
gate3_true_blind_isolation() {
  local rc hits
  rc=0
  hits="$(grep -n -- 'blind-eval' crates/sim-search/Cargo.toml 2>/dev/null)" || rc=$?
  if [ "$rc" -eq 0 ]; then
    note_fail "crates/sim-search/Cargo.toml must never mention blind-eval"
    return 1
  fi
  if [ "$rc" -ne 1 ]; then
    note_fail "grep failed on crates/sim-search/Cargo.toml (status $rc)"
    return 1
  fi
  note_pass "sim-search manifest never enables blind-eval"

  # 唯一開啟者鎖（E8SIM-2 硬化）：逐一掃 crates/*/Cargo.toml，排除定義者 sim-oracle
  # 與唯一合法開啟者 sim-cli，其餘任何 manifest 出現 blind-eval 字串即 FAIL。
  local manifest crate
  for manifest in crates/*/Cargo.toml; do
    crate="$(basename -- "$(dirname -- "$manifest")")"
    case "$crate" in
      sim-oracle|sim-cli) continue ;;
    esac
    rc=0
    hits="$(grep -n -- 'blind-eval' "$manifest" 2>/dev/null)" || rc=$?
    if [ "$rc" -eq 0 ]; then
      note_fail "$manifest enables blind-eval (only sim-cli may do so)"
      return 1
    fi
    if [ "$rc" -ne 1 ]; then
      note_fail "grep failed on $manifest (status $rc)"
      return 1
    fi
  done
  note_pass "sole-enabler lock: no crate manifest other than sim-cli enables blind-eval"

  rc=0
  hits="$(grep -RInE -- 'BlindHoldoutVault|BlindUnsealToken' crates/sim-core/src 2>/dev/null)" || rc=$?
  if [ "$rc" -eq 0 ]; then
    note_fail "crates/sim-core/src contains a blind-vault identifier"
    return 1
  fi
  if [ "$rc" -ne 1 ]; then
    note_fail "grep failed on crates/sim-core/src (status $rc)"
    return 1
  fi
  note_pass "sim-core/src free of blind-vault identifiers"

  if ! cargo check -p sim-search --all-targets; then
    note_fail "independent cargo check -p sim-search --all-targets failed"
    return 1
  fi
  note_pass "independent cargo check -p sim-search --all-targets"
  return 0
}

# Gate 4：Paper 1 絕對隔離（字面值僅以拼接組合存在於本腳本）。
gate4_paper1_isolation() {
  local rc hits
  rc=0
  hits="$(grep -RInF --exclude-dir=.git --exclude-dir=target -e "$P1_DOI_1" -e "$P1_DOI_2" -e "$P1_REPO" $SCAN_PATHS 2>/dev/null)" || rc=$?
  if [ "$rc" -eq 0 ]; then
    note_fail "forbidden Paper 1 literal found in: $(hit_files "$hits")"
    return 1
  fi
  if [ "$rc" -ne 1 ]; then
    note_fail "Paper 1 scan failed (grep status $rc)"
    return 1
  fi
  note_pass "crates/ docs/ README.md scripts/ contain no forbidden Paper 1 literal"
  return 0
}

# Gate 5：撤回數值防呆 + Zone A 禁 println!/eprintln!。
gate5_withdrawn_and_zone_a_output() {
  local rc hits crate
  rc=0
  # -i（E8SIM-2 硬化）：舊版標記不分大小寫，避免漏抓大寫或空白變體。
  hits="$(grep -RInE -i --exclude-dir=.git --exclude-dir=target -e "$P5_NUM_1" -e "$P5_NUM_2" -e "$P5_PAT" $SCAN_PATHS 2>/dev/null)" || rc=$?
  if [ "$rc" -eq 0 ]; then
    note_fail "withdrawn literature value/marker found in: $(hit_files "$hits")"
    return 1
  fi
  if [ "$rc" -ne 1 ]; then
    note_fail "withdrawn-value scan failed (grep status $rc)"
    return 1
  fi
  note_pass "crates/ docs/ README.md scripts/ contain no withdrawn literature value/marker"

  for crate in $ZONE_A_CRATES; do
    rc=0
    hits="$(grep -RInE -- 'e?println!' "crates/$crate/src" 2>/dev/null)" || rc=$?
    if [ "$rc" -eq 0 ]; then
      note_fail "Zone A crate $crate has println!/eprintln! in src/"
      return 1
    fi
    if [ "$rc" -ne 1 ]; then
      note_fail "stdout scan failed for crates/$crate/src (grep status $rc)"
      return 1
    fi
    note_pass "crate $crate src/ has no println!/eprintln!"
  done
  return 0
}

# Gate 6：品質與回歸鎖（依 --static-only / --delta / --full 採不同深度）。
GATE6_MODE="full"
GATE6_DELTA_CRATES=""

# --delta：由 git diff 取受影響 crate，並沿依賴方向擴散（避免漏測下游）。
affected_crates_for_delta() {
  local base="$1" changed crates="" c
  if ! changed="$(git diff --name-only "$base"...HEAD 2>/dev/null)"; then
    changed="$(git diff --name-only "$base" 2>/dev/null)" || return 1
  fi
  if [ -z "$changed" ]; then
    printf ""
    return 0
  fi
  # 根 manifest／lock 或 toolchain 變動 → 六個 crate 全測。
  if printf "%s\\n" "$changed" | grep -qE '^(Cargo\\.(toml|lock)|rust-toolchain)'; then
    printf "sim-core sim-geom sim-fields sim-oracle sim-search sim-cli\\n"
    return 0
  fi
  for c in sim-core sim-geom sim-fields sim-oracle sim-search sim-cli; do
    if printf "%s\n" "$changed" | grep -q "^crates/$c/"; then
      crates="$crates $c"
    fi
  done
  case " $crates " in *" sim-core "*) crates="$crates sim-geom sim-fields sim-oracle sim-search sim-cli" ;; esac
  case " $crates " in *" sim-geom "*) crates="$crates sim-fields sim-search sim-cli" ;; esac
  case " $crates " in *" sim-fields "*) crates="$crates sim-search sim-cli" ;; esac
  case " $crates " in *" sim-oracle "*) crates="$crates sim-search sim-cli" ;; esac
  case " $crates " in *" sim-search "*) crates="$crates sim-cli" ;; esac
  printf "%s\n" "$crates" | tr " " "\n" | awk 'NF && !seen[$0]++' | tr "\n" " "
}

gate6_quality() {
  if cargo fmt --all -- --check; then
    note_pass "cargo fmt --all -- --check"
  else
    note_fail "cargo fmt --all -- --check"
    return 1
  fi

  if [ "$GATE6_MODE" = "fmt-only" ]; then
    note_pass "clippy/tests skipped (--static-only)"
    return 0
  fi

  if RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps; then
    note_pass "RUSTDOCFLAGS=-D warnings cargo doc --workspace --no-deps"
  else
    note_fail "RUSTDOCFLAGS=-D warnings cargo doc --workspace --no-deps"
    return 1
  fi

  if [ "$GATE6_MODE" = "full" ]; then
    if cargo test --doc --workspace; then
      note_pass "cargo test --doc --workspace"
    else
      note_fail "cargo test --doc --workspace"
      return 1
    fi
  fi

  if [ "$GATE6_MODE" = "delta" ]; then
    local crate
    if [ -z "$GATE6_DELTA_CRATES" ]; then
      note_pass "no crate changes vs base; clippy/tests skipped (--delta)"
      return 0
    fi
    for crate in $GATE6_DELTA_CRATES; do
      if cargo clippy -p "$crate" --all-targets -- -D warnings; then
        note_pass "clippy -p $crate (--delta)"
      else
        note_fail "clippy -p $crate (--delta)"
        return 1
      fi
    done
    for crate in $GATE6_DELTA_CRATES; do
      if cargo test -p "$crate"; then
        note_pass "test -p $crate (--delta)"
      else
        note_fail "test -p $crate (--delta)"
        return 1
      fi
    done
    case " $GATE6_DELTA_CRATES " in
      *" sim-oracle "*)
        if cargo test -p sim-oracle; then
          note_pass "cargo test -p sim-oracle (default features, no blind-eval)"
        else
          note_fail "cargo test -p sim-oracle (default features, no blind-eval)"
          return 1
        fi
        if cargo test -p sim-oracle --features blind-eval; then
          note_pass "cargo test -p sim-oracle --features blind-eval"
        else
          note_fail "cargo test -p sim-oracle --features blind-eval"
          return 1
        fi
        ;;
    esac
    return 0
  fi

  if cargo clippy --workspace --all-targets -- -D warnings; then
    note_pass "cargo clippy --workspace --all-targets -- -D warnings"
  else
    note_fail "cargo clippy --workspace --all-targets -- -D warnings"
    return 1
  fi

  if cargo test --workspace; then
    note_pass "cargo test --workspace"
  else
    note_fail "cargo test --workspace"
    return 1
  fi

  # E8SIM-2 硬化：獨立覆蓋 sim-oracle 的預設（無 feature）編譯狀態。
  # 因 sim-cli 會觸發 workspace feature unification，cargo test --workspace 始終開著 blind-eval。
  if cargo test -p sim-oracle; then
    note_pass "cargo test -p sim-oracle (default features, no blind-eval)"
  else
    note_fail "cargo test -p sim-oracle (default features, no blind-eval)"
    return 1
  fi

  if cargo test -p sim-oracle --features blind-eval; then
    note_pass "cargo test -p sim-oracle --features blind-eval"
  else
    note_fail "cargo test -p sim-oracle --features blind-eval"
    return 1
  fi
  return 0
}

run_gate() {
  local number="$1"
  local title="$2"
  local fn="$3"
  gate_header "$number" "$title"
  if "$fn"; then
    printf "GATE %s: PASS — %s\n" "$number" "$title"
  else
    printf "GATE %s: FAIL — %s\n" "$number" "$title"
    GATE_FAILURES=$((GATE_FAILURES + 1))
  fi
}

usage() {
  printf "usage: bash scripts/check_zone_a_zero_dep.sh [--full|--static-only|--only-gate N|--delta <base>]\n"
}

main() {
  local mode="full" only_gate="" delta_base="" gates n count
  while [ $# -gt 0 ]; do
    case "$1" in
      --full) mode="full"; shift ;;
      --static-only) mode="static"; shift ;;
      --only-gate) mode="only"; only_gate="${2:-}"; shift 2 ;;
      --delta) mode="delta"; delta_base="${2:-}"; shift 2 ;;
      -h|--help) usage; return 0 ;;
      *) printf "unknown argument: %s\n" "$1"; usage; return 2 ;;
    esac
  done
  if [ "$mode" = "only" ]; then
    case "$only_gate" in [1-6]) ;; *) printf "--only-gate expects 1..6\n"; return 2 ;; esac
  fi
  if [ "$mode" = "delta" ]; then
    if [ -z "$delta_base" ] || ! git rev-parse --verify "$delta_base^{commit}" >/dev/null 2>&1; then
      printf "--delta expects a valid git ref\n"
      return 2
    fi
    GATE6_MODE="delta"
    GATE6_DELTA_CRATES="$(affected_crates_for_delta "$delta_base")"
  elif [ "$mode" = "static" ]; then
    GATE6_MODE="fmt-only"
  else
    GATE6_MODE="full"
  fi

  printf "e8-simulator :: Zone A six-gate guard\n"
  printf "repo root: %s\n" "$REPO_ROOT"
  printf "mode: %s" "$mode"
  case "$mode" in
    only) printf " (gate %s)" "$only_gate" ;;
    delta) printf " (base %s; crates: %s)" "$delta_base" "${GATE6_DELTA_CRATES:-none}" ;;
  esac
  printf "\n"

  if [ "$mode" = "only" ]; then
    gates="$only_gate"
  else
    gates="1 2 3 4 5 6"
  fi
  for n in $gates; do
    case "$n" in
      1) run_gate 1 "Zone A 零外部依賴" gate1_zone_a_zero_external_deps ;;
      2) run_gate 2 "Zone A 禁 unsafe" gate2_forbid_unsafe ;;
      3) run_gate 3 "真・盲測編譯期隔離" gate3_true_blind_isolation ;;
      4) run_gate 4 "Paper 1 絕對隔離掃描" gate4_paper1_isolation ;;
      5) run_gate 5 "Paper 5 撤回防呆 + Zone A 禁輸出" gate5_withdrawn_and_zone_a_output ;;
      6) run_gate 6 "品質與回歸鎖" gate6_quality ;;
    esac
  done

  printf "\n== Summary ==\n"
  if [ "$GATE_FAILURES" -ne 0 ]; then
    printf "RESULT: FAIL — %s gate(s) failed\n" "$GATE_FAILURES"
    return 1
  fi
  count="$(printf "%s" "$gates" | wc -w | tr -d " ")"
  if [ "$count" = "6" ]; then
    printf "RESULT: PASS — all 6 gates green\n"
  else
    printf "RESULT: PASS — %s selected gate(s) green\n" "$count"
  fi
  if [ "$GATE6_MODE" = "full" ]; then
    printf "VERIFIED_TREE_SHA=%s\n" "$(git rev-parse "HEAD^{tree}")"
  fi
  return 0
}

main "$@"
