#!/usr/bin/env bash
# CPF-5 SF-6 — saha rubrik %100 yalnızca terminal (Hub / iki sekmeli GUI yok).
#
# Önkoşul: Explorer kapalı; .app içindeki explorer-desktop bu repodaki
# LERTIVAINT_CPF5_SANDBOX_FIELD_EXPORT desteğine sahip (yeni dmg veya yerel cargo build).
#
#   bash scripts/mac-explorer-cpf5-sandbox-field-100-terminal.sh
#   bash scripts/mac-explorer-cpf5-sandbox-field-100-terminal.sh "/Applications/Lertivaint Explorer.app"
#
# Son adım günlük sürücü için persist production_sandbox_enabled=0 bırakır.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
DEFAULT_APP="/Applications/Lertivaint Explorer.app"
APP="${1:-$DEFAULT_APP}"
if [[ "${APP}" != *".app"* ]] || [[ "${APP}" == \#* ]]; then
  APP="${DEFAULT_APP}"
fi

CONTRACT="cpf5-sandbox-field-100-terminal-v1"
MIN_GIT="e907d70e"
SUPPORT="${HOME}/Library/Application Support/lertivaint"
PERSIST="${SUPPORT}/profiles/default/shell-state.json"
SANDBOX_JSON="${SUPPORT}/cpf5-sandbox-status-last.json"
MIN_PCT="${CPF5_FIELD_MIN_PERCENT:-100}"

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

patch_production_sandbox_pref() {
  local want="$1"
  python3 - <<'PY' "${PERSIST}" "${want}"
import json, os, sys
path, want = sys.argv[1], sys.argv[2] == "1"
os.makedirs(os.path.dirname(path), exist_ok=True)
data = {}
if os.path.isfile(path):
    with open(path, encoding="utf-8") as f:
        data = json.load(f)
settings = data.setdefault("shell_settings", {})
settings["production_sandbox_enabled"] = want
with open(path, "w", encoding="utf-8") as f:
    json.dump(data, f, indent=2)
    f.write("\n")
print(f"persist: production_sandbox_enabled={want}")
PY
}

stage_cef_from_app() {
  local res="${APP}/Contents/Resources/macos-beta-cef-resources"
  local man="${res}/cef-bundle-manifest.json"
  if [[ ! -f "${man}" ]]; then
    echo "HATA: ${man} yok"
    exit 3
  fi
  eval "$(
    node -e "
      const fs = require('fs');
      const res = process.argv[1];
      const m = JSON.parse(fs.readFileSync(res + '/cef-bundle-manifest.json', 'utf8'));
      const join = (rel) => res + '/' + String(rel || '').replace(/^\\//, '');
      const shim = m.shim_dylib_relative ? join(m.shim_dylib_relative) : '';
      const renderer = m.explorer_renderer_relative ? join(m.explorer_renderer_relative) : join('bin/explorer-renderer');
      console.log('export LERTIVAINT_MACOS_CEF_STAGE_DIR=' + JSON.stringify(res));
      if (shim) console.log('export LERTIVAINT_CEF_SHIM_PATH=' + JSON.stringify(shim));
      console.log('export LERTIVAINT_CEF_ROOT=' + JSON.stringify(res));
      console.log('export LERTIVAINT_RENDERER_BIN=' + JSON.stringify(renderer));
      const helper = join(m.subprocess_helper_relative);
      console.log('export LERTIVAINT_CEF_SUBPROCESS_PATH=' + JSON.stringify(helper));
      console.log('export RENDERER_BIN=' + JSON.stringify(renderer));
    " "${res}"
  )"
  local lib="${res}/lib"
  if [[ -d "${lib}" ]]; then
    export DYLD_LIBRARY_PATH="${lib}${DYLD_LIBRARY_PATH:+:${DYLD_LIBRARY_PATH}}"
  fi
  export LERTIVAINT_PRODUCTION_RENDERER=1
  export LERTIVAINT_PAINT_BACKEND=cef-embed
  export LERTIVAINT_MACOS_DESKTOP_BETA=1
  export LERTIVAINT_CEF_EMBEDDED_IN_APP=1
  export LERTIVAINT_CEF_USER_DATA="${LERTIVAINT_CEF_USER_DATA:-${TMPDIR:-/tmp}/lertivaint-cpf5-field-$$}"
  rm -rf "${LERTIVAINT_CEF_USER_DATA}"
  mkdir -p "${LERTIVAINT_CEF_USER_DATA}"
  export LERTIVAINT_OSR_SHM=1
  mkdir -p "${SUPPORT}/osr-shm"
  export LERTIVAINT_OSR_SHM_DIR="${LERTIVAINT_OSR_SHM_DIR:-${SUPPORT}/osr-shm}"
}

echo "=== mac-explorer-cpf5-sandbox-field-100-terminal ==="
echo "contract: ${CONTRACT}"
echo "app: ${APP}"
HEAD="$(git -C "${ROOT}" rev-parse --short HEAD 2>/dev/null || echo '?')"
echo "repo: ${ROOT} @ ${HEAD}"
echo "min_field_completeness_percent: ${MIN_PCT}"

if ! git -C "${ROOT}" merge-base --is-ancestor "${MIN_GIT}" HEAD 2>/dev/null; then
  echo "HATA: repo çok eski — önce: cd \"${ROOT}\" && git pull origin main" >&2
  echo "  (gerekli commit: ${MIN_GIT}+, PR #1285)" >&2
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
    echo "  ipucu: cargo workspace → ${ROOT}/target/release/explorer-desktop" >&2
    exit 3
  fi
  local c
  for c in \
    "${ROOT}/target/release/explorer-desktop" \
    "${ROOT}/target/x86_64-apple-darwin/release/explorer-desktop" \
    "${ROOT}/target/aarch64-apple-darwin/release/explorer-desktop" \
    "${tauri_dir}/target/release/explorer-desktop" \
    "${tauri_dir}/target/x86_64-apple-darwin/release/explorer-desktop" \
    "${tauri_dir}/target/aarch64-apple-darwin/release/explorer-desktop"; do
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

EXPORT_BIN="$(resolve_export_bin)"
export EXPLORER_DESKTOP_BIN="${EXPORT_BIN}"
echo "export_bin: ${EXPORT_BIN}"

cpf5_export_binary_capable() {
  local bin="$1"
  if strings "${bin}" 2>/dev/null | grep -qE \
    'LERTIVAINT_CPF5_SANDBOX_FIELD_EXPORT|cpf5-sandbox-field-export|cpf5_sandbox_field_export'; then
    return 0
  fi
  case "${bin}" in
    "${ROOT}/target/release/explorer-desktop" | \
    "${ROOT}/target/"*/release/explorer-desktop)
      if git -C "${ROOT}" merge-base --is-ancestor "${MIN_GIT}" HEAD 2>/dev/null; then
        return 0
      fi
      ;;
  esac
  return 1
}

if ! cpf5_export_binary_capable "${EXPORT_BIN}"; then
  local_alt=""
  while IFS= read -r -d '' c; do
    if cpf5_export_binary_capable "${c}"; then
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
    echo "HATA: headless CPF-5 için yerel explorer-desktop yok veya eski (dmg 0.0.43 yeterli değil)." >&2
    echo "" >&2
    echo "Binary genelde workspace target altında:" >&2
    echo "  ls -la ~/lertivaint/target/release/explorer-desktop" >&2
    echo "" >&2
    echo "Yoksa:" >&2
    echo "  cd ~/lertivaint" >&2
    echo "  eval \"\$(bash scripts/mac-explorer-build-headless-export-binary.sh)\"" >&2
    echo "  bash scripts/mac-explorer-cpf5-sandbox-field-100-terminal.sh" >&2
    echo "" >&2
    echo "Not: dmg tek başına ~%60 (SDL +10); slots/enforce/seatbelt için yerel binary şart." >&2
    exit 3
  fi
fi

quit_explorer
patch_production_sandbox_pref 0

stage_cef_from_app

export LERTIVAINT_CPF5_SANDBOX_FIELD_EXPORT=1
export LERTIVAINT_CARGO_AUDIT_STRICT="${LERTIVAINT_CARGO_AUDIT_STRICT:-1}"
export LERTIVAINT_CARGO_DENY_STRICT="${LERTIVAINT_CARGO_DENY_STRICT:-1}"
export LERTIVAINT_THREAT_REVIEW_STAMP="${LERTIVAINT_THREAT_REVIEW_STAMP:-2026-11-12}"
export LERTIVAINT_BOUNTY_SLA_ACK="${LERTIVAINT_BOUNTY_SLA_ACK:-1}"

echo ""
echo "--- headless parity export (2-origin + rubrik ölçüm env) ---"
bash "${ROOT}/scripts/mac-explorer-export-operator-parity-json.sh" "${APP}"

if [[ ! -f "${SANDBOX_JSON}" ]]; then
  echo "HATA: ${SANDBOX_JSON} yazılmadı"
  exit 4
fi

python3 - <<'PY' "${SANDBOX_JSON}" "${MIN_PCT}"
import json, sys
path, min_pct = sys.argv[1], int(sys.argv[2])
d = json.load(open(path))
pct = int(d.get("field_completeness_percent") or 0)
tier = d.get("field_tier") or "?"
print(f"sandbox export: pct={pct} tier={tier}")
print(
    "  enforce=", d.get("sandbox_enforce_effective"),
    "seatbelt=", d.get("macos_seatbelt_effective"),
    "site_pp=", d.get("site_per_process_enforced"),
    "slots=", d.get("active_site_slots"),
    "sdl=", d.get("sdl_production_ready"),
)
if pct < min_pct:
    print(f"HATA: field_completeness_percent {pct} < {min_pct}", file=sys.stderr)
    sys.exit(5)
PY

echo ""
echo "--- cpf5 field-100 signoff (repo verify + kayıt) ---"
bash "${ROOT}/scripts/mac-explorer-cpf5-sandbox-field-100-signoff.sh" "${APP}"

patch_production_sandbox_pref 0
quit_explorer

echo ""
echo "OK: CPF-5 terminal field export tamam (günlük: bash scripts/mac-explorer-open-daily-driver.sh)"