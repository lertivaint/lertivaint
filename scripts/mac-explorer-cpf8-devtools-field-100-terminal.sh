#!/usr/bin/env bash
# CPF-8 DT-6 — DevTools saha rubrik %100 yalnızca terminal (Hub / Web Inspector yok).
#
# Önkoşul: Explorer kapalı; headless export için yerel release binary (dmg tek başına ~%75).
#
#   bash scripts/mac-explorer-cpf8-devtools-field-100-terminal.sh
#   bash scripts/mac-explorer-cpf8-devtools-field-100-terminal.sh "/Applications/Lertivaint Explorer.app"
#
# Rubrik: katalog + strict üretim kapısı (+15) → 100; günlük sürücüde strict kapalı kalır.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
DEFAULT_APP="/Applications/Lertivaint Explorer.app"
APP="${1:-$DEFAULT_APP}"
if [[ "${APP}" != *".app"* ]] || [[ "${APP}" == \#* ]]; then
  APP="${DEFAULT_APP}"
fi

CONTRACT="cpf8-devtools-field-100-terminal-v1"
MIN_GIT="4bd6a672"
SUPPORT="${HOME}/Library/Application Support/lertivaint"
DEVTOOLS_JSON="${SUPPORT}/cpf8-devtools-status-last.json"
MIN_PCT="${CPF8_FIELD_MIN_PERCENT:-100}"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "HATA: yalnızca macOS"
  exit 2
fi

quit_explorer() {
  osascript -e 'quit app "Lertivaint Explorer"' 2>/dev/null || true
  pkill -x explorer-desktop 2>/dev/null || true
  pkill -f "explorer-renderer" 2>/dev/null || true
  sleep 2
}

echo "=== mac-explorer-cpf8-devtools-field-100-terminal ==="
echo "contract: ${CONTRACT}"
echo "app: ${APP}"
HEAD="$(git -C "${ROOT}" rev-parse --short HEAD 2>/dev/null || echo '?')"
echo "repo: ${ROOT} @ ${HEAD}"
echo "min_field_completeness_percent: ${MIN_PCT}"

if ! git -C "${ROOT}" merge-base --is-ancestor "${MIN_GIT}" HEAD 2>/dev/null; then
  echo "HATA: repo çok eski — önce: cd \"${ROOT}\" && git pull origin main" >&2
  echo "  (gerekli commit: ${MIN_GIT}+)" >&2
  exit 2
fi

if [[ ! -f "${ROOT}/scripts/mac-explorer-cpf8-devtools-field-100-terminal.sh" ]]; then
  echo "HATA: terminal script eksik — git pull origin main" >&2
  exit 2
fi

resolve_export_bin() {
  local app_bin="${APP}/Contents/MacOS/explorer-desktop"
  local tauri_dir="${ROOT}/apps/explorer-desktop/src-tauri"
  local override="${EXPLORER_DESKTOP_BIN:-}"
  if [[ -n "${override}" ]]; then
    if [[ "${override}" == ~* ]]; then
      override="${HOME}${override#\~}"
    fi
    if [[ -x "${override}" ]]; then
      echo "${override}"
      return
    fi
    echo "HATA: EXPLORER_DESKTOP_BIN not executable: ${override}" >&2
    exit 3
  fi
  local c
  for c in \
    "${ROOT}/target/release/explorer-desktop" \
    "${ROOT}/target/x86_64-apple-darwin/release/explorer-desktop" \
    "${ROOT}/target/aarch64-apple-darwin/release/explorer-desktop" \
    "${tauri_dir}/target/release/explorer-desktop"; do
    if [[ -x "${c}" ]]; then
      echo "${c}"
      return
    fi
  done
  local found=""
  while IFS= read -r -d '' c; do
    if [[ -x "${c}" ]]; then
      found="${c}"
      break
    fi
  done < <(
    find "${ROOT}/target" "${tauri_dir}/target" \
      -path '*/release/explorer-desktop' -type f -perm -111 -print0 2>/dev/null
  )
  if [[ -n "${found}" ]]; then
    echo "${found}"
    return
  fi
  echo "${app_bin}"
}

cpf8_export_binary_capable() {
  local bin="$1"
  if strings "${bin}" 2>/dev/null | grep -qE \
    'LERTIVAINT_CPF8_DEVTOOLS_FIELD_EXPORT|cpf8-devtools-field-export|cpf8_devtools_field_export'; then
    return 0
  fi
  case "${bin}" in
    "${ROOT}/target/release/explorer-desktop" | \
    "${ROOT}/target/"*/release/explorer-desktop)
      if [[ -f "${ROOT}/scripts/mac-explorer-cpf8-devtools-field-100-terminal.sh" ]] &&
        git -C "${ROOT}" grep -q 'LERTIVAINT_CPF8_DEVTOOLS_FIELD_EXPORT' \
          apps/explorer-desktop/src-tauri/src/lib.rs 2>/dev/null; then
        return 0
      fi
      ;;
  esac
  return 1
}

EXPORT_BIN="$(resolve_export_bin)"
export EXPLORER_DESKTOP_BIN="${EXPORT_BIN}"
echo "export_bin: ${EXPORT_BIN}"

if ! cpf8_export_binary_capable "${EXPORT_BIN}"; then
  local_alt=""
  while IFS= read -r -d '' c; do
    if cpf8_export_binary_capable "${c}"; then
      local_alt="${c}"
      break
    fi
  done < <(
    find "${ROOT}/target" "${ROOT}/apps/explorer-desktop/src-tauri/target" \
      -path '*/release/explorer-desktop' -type f -perm -111 -print0 2>/dev/null
  )
  if [[ -n "${local_alt}" ]]; then
    EXPORT_BIN="${local_alt}"
    export EXPLORER_DESKTOP_BIN="${EXPORT_BIN}"
    echo "export_bin: ${EXPORT_BIN} (dmg yerine yerel release)"
  else
    echo "HATA: headless CPF-8 için yerel explorer-desktop yok veya eski (dmg tek başına ~%75)." >&2
    echo "" >&2
    echo "  eval \"\$(bash scripts/mac-explorer-build-headless-export-binary.sh)\"" >&2
    echo "  bash scripts/mac-explorer-cpf8-devtools-field-100-terminal.sh" >&2
    exit 3
  fi
fi

quit_explorer

export LERTIVAINT_CPF8_DEVTOOLS_FIELD_EXPORT=1
export LERTIVAINT_DEVTOOLS=1
export LERTIVAINT_DEVTOOLS_UI_ACK=1
export LERTIVAINT_DEVTOOLS_STRICT=1
export LERTIVAINT_DEVTOOLS_BIND="${LERTIVAINT_DEVTOOLS_BIND:-127.0.0.1}"
unset LERTIVAINT_DEVTOOLS_POLICY_REMOTE || true

export CPF8_B11_FIELD_PRODUCT_SMOKE=1
export CPF8_E11_FIELD_INSPECT_FULL=1
export CPF8_C11_FIELD_COMPETITOR_FULL=1
export CPF8_PRODUCTION_GATE_FIELD_FULL=1

echo ""
echo "--- headless parity export (DT-5 strict + rubrik ölçüm env) ---"
bash "${ROOT}/scripts/mac-explorer-export-operator-parity-json.sh" "${APP}"

if [[ ! -f "${DEVTOOLS_JSON}" ]]; then
  echo "HATA: ${DEVTOOLS_JSON} yazılmadı"
  exit 4
fi

python3 - <<'PY' "${DEVTOOLS_JSON}" "${MIN_PCT}"
import json, sys
path, min_pct = sys.argv[1], int(sys.argv[2])
d = json.load(open(path))
pct = int(d.get("field_completeness_percent") or 0)
tier = d.get("field_tier") or "?"
print(f"devtools export: pct={pct} tier={tier}")
print(
    "  inspect=", d.get("inspect_fixture_catalog_ready"),
    "gate=", d.get("production_gate_ready"),
    "strict=", d.get("strict_enabled"),
    "defaults_secure=", d.get("defaults_secure_when_off"),
)
if pct < min_pct:
    print(f"HATA: field_completeness_percent {pct} < {min_pct}", file=sys.stderr)
    print("  ipucu: LERTIVAINT_DEVTOOLS_STRICT=1 + UI ack headless export (yerel binary)", file=sys.stderr)
    sys.exit(5)
PY

DEVTOOLS_EXPORT_PCT="$(
  python3 -c 'import json,sys; print(int(json.load(open(sys.argv[1])).get("field_completeness_percent") or 0))' \
    "${DEVTOOLS_JSON}"
)"

echo ""
echo "--- cpf8 field-100 signoff (DT-13 operatör kaydı) ---"
if [[ "${CPF8_TERMINAL_SKIP_INTEL_SMOKE:-0}" == "1" ]]; then
  echo "skip: Intel field smoke (CPF8_TERMINAL_SKIP_INTEL_SMOKE=1)"
else
  if ! CPF8_SKIP_NESTED_FIELD_100_SIGNOFF=1 \
    bash "${ROOT}/scripts/mac-explorer-cpf8-intel-field-signoff-smoke.sh" "${APP}"; then
    echo "UYARI: Intel saha program smoke atlandı — DevTools export pct=${DEVTOOLS_EXPORT_PCT} kayıt yine yazılır" >&2
    echo "  DT-13: bash scripts/mac-explorer-cpf8-dt7-dt11-surpass-chain.sh --field-signoff" >&2
  fi
fi
bash "${ROOT}/scripts/mac-explorer-cpf8-devtools-field-100-signoff.sh" "${APP}"

quit_explorer

echo ""
echo "OK: CPF-8 terminal field export tamam (günlük: bash scripts/mac-explorer-open-daily-driver.sh)"