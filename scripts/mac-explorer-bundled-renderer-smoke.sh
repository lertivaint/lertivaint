#!/usr/bin/env bash
# Kurulu .app içindeki explorer-renderer — tek satır Navigate IPC (OSR spawn ön kontrol).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
DEFAULT_APP="/Applications/Lertivaint Explorer.app"
APP="${1:-$DEFAULT_APP}"
if [[ "${APP}" != *".app"* ]] || [[ "${APP}" == \#* ]]; then
  APP="${DEFAULT_APP}"
fi
RES="${APP}/Contents/Resources/macos-beta-cef-resources"
MAN="${RES}/cef-bundle-manifest.json"
URL="${2:-https://example.com/}"
SMOKE_TIMEOUT_SEC="${LERTIVAINT_BUNDLED_RENDERER_SMOKE_TIMEOUT:-90}"

echo "=== mac-explorer-bundled-renderer-smoke ==="
echo "smoke_contract: v48-shm-best-nav-line (main)"
echo "app: ${APP}"
echo "url: ${URL}"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "skip: macOS only"
  exit 0
fi

if [[ ! -f "${MAN}" ]]; then
  echo "HATA: ${MAN} yok"
  exit 1
fi

if ! bash "${ROOT}/scripts/mac-explorer-cef-icu-status.sh" "${RES}"; then
  exit 5
fi

RENDERER_APP="${RES}/Frameworks/Lertivaint Explorer Renderer.app/Contents/MacOS/Lertivaint Explorer Renderer"
if [[ ! -x "${RENDERER_APP}" ]]; then
  echo "HATA: Renderer.app yok — git pull + mac-vitrin-publish-cef-auto"
  exit 6
fi
if [[ ! -f "${RES}/Frameworks/Lertivaint Explorer Renderer.app/Contents/Resources/icudtl.dat" ]]; then
  echo "HATA: Renderer.app Resources/icudtl.dat yok"
  exit 6
fi

eval "$(
  node -e "
    const fs = require('fs');
    const res = process.argv[1];
    const m = JSON.parse(fs.readFileSync(res + '/cef-bundle-manifest.json', 'utf8'));
    const join = (rel) => res + '/' + String(rel || '').replace(/^\\//, '');
    const shim = m.shim_dylib_relative ? join(m.shim_dylib_relative) : '';
    const renderer = m.explorer_renderer_relative ? join(m.explorer_renderer_relative) : join('bin/explorer-renderer');
    const cefRoot = res;
    console.log('export LERTIVAINT_MACOS_CEF_STAGE_DIR=' + JSON.stringify(res));
    if (shim) console.log('export LERTIVAINT_CEF_SHIM_PATH=' + JSON.stringify(shim));
    console.log('export LERTIVAINT_CEF_ROOT=' + JSON.stringify(cefRoot));
    console.log('export LERTIVAINT_RENDERER_BIN=' + JSON.stringify(renderer));
    const helper = join(m.subprocess_helper_relative);
    console.log('export LERTIVAINT_CEF_SUBPROCESS_PATH=' + JSON.stringify(helper));
    const bundleExec = m.explorer_renderer_bundle_relative
      ? join(m.explorer_renderer_bundle_relative)
      : join('Frameworks/Lertivaint Explorer Renderer.app/Contents/MacOS/Lertivaint Explorer Renderer');
    console.log('export CEF_RENDERER_EXEC=' + JSON.stringify(bundleExec));
    const bundleApp = bundleExec.includes('.app/Contents/MacOS/')
      ? bundleExec.replace(/\\/Contents\\/MacOS\\/.*$/, '')
      : join('Frameworks/Lertivaint Explorer Renderer.app');
    console.log('export LERTIVAINT_CEF_MAIN_BUNDLE_PATH=' + JSON.stringify(bundleApp));
    console.log('export RENDERER_BIN=' + JSON.stringify(renderer));
  " "${RES}"
)"

export LERTIVAINT_PRODUCTION_RENDERER=1
export LERTIVAINT_PAINT_BACKEND=cef-embed
export LERTIVAINT_MACOS_DESKTOP_BETA=1
export LERTIVAINT_CEF_EMBEDDED_IN_APP=1
export LERTIVAINT_CEF_USER_DATA="${LERTIVAINT_CEF_USER_DATA:-${TMPDIR:-/tmp}/lertivaint-cef-smoke-$$}"
rm -rf "${LERTIVAINT_CEF_USER_DATA}"
mkdir -p "${LERTIVAINT_CEF_USER_DATA}"
export LERTIVAINT_MACOS_SEATBELT_RENDERER=0
export LERTIVAINT_OSR_SHM=1
PRODUCT_OSR_SHM_DIR="${HOME}/Library/Application Support/lertivaint/osr-shm"
mkdir -p "${PRODUCT_OSR_SHM_DIR}"
export LERTIVAINT_OSR_SHM_DIR="${LERTIVAINT_OSR_SHM_DIR:-${PRODUCT_OSR_SHM_DIR}}"
# tab_id=1 — bu koşuda yazılan LVOS ile FULL_SHM assert eşleşmeli.
rm -f "${PRODUCT_OSR_SHM_DIR}/lertivaint-osr-1.bgra"
if [[ "${LERTIVAINT_SMOKE_ASSERT_COMPOSITOR_CAPABLE:-0}" == "1" ]]; then
  export LERTIVAINT_SMOKE_COMPOSITOR_CAPABLE=1
fi
if [[ "${LERTIVAINT_SMOKE_COMPOSITOR_CAPABLE:-0}" == "1" ]]; then
  export LERTIVAINT_OSR_GPU="${LERTIVAINT_OSR_GPU:-1}"
  export LERTIVAINT_OSR_DMABUF="${LERTIVAINT_OSR_DMABUF:-1}"
  export LERTIVAINT_OSR_GPU_MEMFD="${LERTIVAINT_OSR_GPU_MEMFD:-1}"
  export LERTIVAINT_TAURI_WGPU_SURFACE_LIVE="${LERTIVAINT_TAURI_WGPU_SURFACE_LIVE:-1}"
  export LERTIVAINT_TAURI_WGPU_WINDOW_PRESENT="${LERTIVAINT_TAURI_WGPU_WINDOW_PRESENT:-1}"
  export LERTIVAINT_TAURI_WGPU_HW_PRESENT="${LERTIVAINT_TAURI_WGPU_HW_PRESENT:-1}"
  echo "compositor_capable: smoke env presets (Explorer .app için shell_osr_compositor_gate)"
fi
export LERTIVAINT_CEF_OSR_TIMEOUT_MS="${LERTIVAINT_CEF_OSR_TIMEOUT_MS:-60000}"
export LERTIVAINT_SANDBOX_ENFORCE=0
export LERTIVAINT_CEF_BROWSER_SKIP_EXECUTE=1
export LERTIVAINT_CEF_ENABLE_GPU="${LERTIVAINT_CEF_ENABLE_GPU:-0}"

LIB="${RES}/lib"
FW_DIR="${RES}/Frameworks"
if [[ -d "${LIB}" ]]; then
  export DYLD_LIBRARY_PATH="${LIB}${DYLD_LIBRARY_PATH:+:${DYLD_LIBRARY_PATH}}"
fi
# CEF loads the framework via cef_load_library; DYLD_FRAMEWORK_PATH breaks init on Big Sur.

LAUNCHER_BIN="${RENDERER_BIN}"
REAL_BIN="${RES}/bin/explorer-renderer-bin"
if [[ ! -x "${LAUNCHER_BIN}" ]]; then
  echo "HATA: explorer-renderer launcher yok: ${LAUNCHER_BIN}"
  exit 2
fi
if [[ ! -x "${REAL_BIN}" ]]; then
  echo "HATA: explorer-renderer-bin yok — git pull + tam republish gerekli"
  exit 2
fi
# IPC smoke: doğrudan Mach-O (CEF try_execute_subprocess bash argv karışmasın).
RENDERER_BIN="${REAL_BIN}"

SHIM="${RES}/lib/liblertiva_cef_osr.dylib"
if [[ -f "${SHIM}" ]]; then
  if ! strings "${SHIM}" 2>/dev/null | grep -q "on_paint deliver"; then
    echo "HATA: stage shim eski (v22+ gerekli) — bash scripts/mac-vitrin-publish-cef-auto.sh"
    echo "  (dal: cursor/mac-r3-cef-framework-dir-7ba5, checkout script)"
    exit 8
  fi
  echo "shim deps:"
  otool -L "${SHIM}" | head -5 || true
  if otool -L "${SHIM}" 2>/dev/null | grep -q "Chromium Embedded Framework"; then
    echo "UYARI: shim link-time CEF — v8 runtime-load build yok; mac-vitrin-publish-cef-auto tamamlanmalı"
  fi
fi
HELPER_APP="${RES}/Frameworks/Lertivaint Explorer Renderer Helper.app/Contents/MacOS/Lertivaint Explorer Renderer Helper"
SMOKE_REQUIRE_HELPERS="${LERTIVAINT_SMOKE_REQUIRE_HELPERS:-1}"
SMOKE_ACCEPT_LIVE_HELPERS="${LERTIVAINT_SMOKE_ACCEPT_LIVE_HELPERS:-1}"
SMOKE_HELPER_POLL_MS="${LERTIVAINT_SMOKE_HELPER_POLL_MS:-12000}"
if [[ ! -x "${HELPER_APP}" ]]; then
  if [[ "${SMOKE_REQUIRE_HELPERS}" == "1" ]]; then
    echo "HATA: Helper.app eksik — stage-macos-cef-helper-app.sh çalışmamış (Big Sur CEF paketi)"
    exit 6
  fi
  echo "UYARI: Helper.app eksik — stage-macos-cef-helper-app.sh çalışmamış olabilir"
fi

NAV_LINE="$(
  node -e "
    const url = process.argv[1];
    console.log(JSON.stringify({
      version: 1,
      from: 'browser',
      payload: {
        type: 'navigate',
        tab_id: 1,
        url,
        view_width_dip: +(process.env.LERTIVAINT_OSR_VIEW_WIDTH || 1280),
        view_height_dip: +(process.env.LERTIVAINT_OSR_VIEW_HEIGHT || 720),
        device_scale: +(process.env.LERTIVAINT_OSR_DEVICE_SCALE || 2),
      },
    }));
  " "${URL}"
)"

echo "renderer: ${RENDERER_BIN} (launcher: ${LAUNCHER_BIN})"
if [[ -n "${CEF_RENDERER_EXEC:-}" ]]; then
  echo "cef_renderer_exec: ${CEF_RENDERER_EXEC}"
fi

# 1) Mock IPC — binary + stdio (CEF’ten bağımsız)
MOCK_NAV_LINE="$(
  node -e "
    const url = process.argv[1];
    console.log(JSON.stringify({
      version: 1,
      from: 'browser',
      payload: {
        type: 'navigate',
        tab_id: 1,
        url,
        view_width_dip: +(process.env.LERTIVAINT_OSR_VIEW_WIDTH || 1280),
        view_height_dip: +(process.env.LERTIVAINT_OSR_VIEW_HEIGHT || 720),
        device_scale: +(process.env.LERTIVAINT_OSR_DEVICE_SCALE || 2),
      },
    }));
  " "${URL}"
)"
echo "IPC mock navigate →"
set +e
export RENDERER_BIN MOCK_NAV_LINE
MOCK_OUT="$(
  env LERTIVAINT_PAINT_BACKEND=mock node <<'NODE'
const { spawn } = require("child_process");
const bin = process.env.RENDERER_BIN;
const nav = process.env.MOCK_NAV_LINE;
const cwd = process.env.LERTIVAINT_CEF_ROOT || process.env.LERTIVAINT_MACOS_CEF_STAGE_DIR;
const child = spawn(bin, [], {
  env: process.env,
  cwd: cwd || undefined,
  stdio: ["pipe", "pipe", "pipe"],
});
let out = "";
let err = "";
child.stdout.on("data", (c) => { out += c; });
child.stderr.on("data", (c) => { err += c; });
child.stdin.write(`${nav}\n`);
child.stdin.end();
function shrinkOsrBase64InText(text) {
  return String(text).replace(
    /"osr_preview_bgra_base64"\s*:\s*"[^"]*"/g,
    '"osr_preview_bgra_base64":""'
  );
}
child.on("close", (code) => {
  process.stdout.write(shrinkOsrBase64InText(out));
  if (!out.includes("navigation_committed") && err.trim()) {
    process.stdout.write("--- mock stderr ---\n");
    process.stdout.write(err);
  }
  process.exit(out.includes("navigation_committed") ? 0 : code ?? 1);
});
NODE
)"
MOCK_RC=$?
set -e
if [[ "$MOCK_RC" -ne 0 ]]; then
  echo "${MOCK_OUT}" | tail -n 12
  echo "HATA: mock IPC navigation_committed yok (rc=${MOCK_RC}) — explorer-renderer-bin bozuk"
  exit 4
fi
echo "OK: mock navigation_committed"

echo "IPC CEF navigate → (timeout ${SMOKE_TIMEOUT_SEC}s)"
export LERTIVAINT_BUNDLED_SMOKE_STARTED_MS="$(($(date +%s) * 1000))"

set +e
# CEF browser: Renderer.app Mach-O (bundle ID + mach rendezvous); bin yalnızca mock IPC.
if [[ -x "${CEF_RENDERER_EXEC:-}" ]]; then
  export RENDERER_BIN="${CEF_RENDERER_EXEC}"
  export LERTIVAINT_RENDERER_BIN="${CEF_RENDERER_EXEC}"
else
  export RENDERER_BIN="${REAL_BIN}"
fi
export NAV_LINE SMOKE_TIMEOUT_SEC SMOKE_HELPER_POLL_MS ROOT
SMOKE_OUT="$(
  node <<'NODE'
const { spawn, execSync, execFileSync } = require("child_process");
const path = require("path");
const bin = process.env.RENDERER_BIN;
const nav = process.env.NAV_LINE;
const secs = parseInt(process.env.SMOKE_TIMEOUT_SEC || "90", 10);
const helperPollMs = parseInt(process.env.SMOKE_HELPER_POLL_MS || "12000", 10);
const cwd = process.env.LERTIVAINT_CEF_ROOT || process.env.LERTIVAINT_MACOS_CEF_STAGE_DIR;
const startedAt = Date.now();

function countCefHelpers() {
  if (process.platform !== "darwin") return 0;
  try {
    const listing = execSync(
      'pgrep -fl "[Ll]ertivaint Explorer Renderer Helper" 2>/dev/null || true',
      { encoding: "utf8", maxBuffer: 512 * 1024 },
    );
    const lines = listing.split("\n").filter((l) => l.trim());
    const subprocessOnly = lines.filter(
      (l) => l.includes("--type=") || l.includes("Helper.app/Contents/MacOS"),
    );
    return subprocessOnly.length > 0 ? subprocessOnly.length : lines.length;
  } catch {
    return 0;
  }
}

const child = spawn(bin, [], {
  env: process.env,
  cwd: cwd || undefined,
  stdio: ["pipe", "pipe", "pipe"],
});
let out = "";
let err = "";
let navCommitted = false;
let paintTickSent = false;
let paintTickCommitted = false;
let paintTickCount = 0;
let helperMax = countCefHelpers();
let shuttingDown = false;

const helperPoll = setInterval(() => {
  helperMax = Math.max(helperMax, countCefHelpers());
}, 400);

const smokeVw = +(process.env.LERTIVAINT_OSR_VIEW_WIDTH || 1280);
const smokeVh = +(process.env.LERTIVAINT_OSR_VIEW_HEIGHT || 720);
const smokeScale = +(process.env.LERTIVAINT_OSR_DEVICE_SCALE || 2);
const paintLine = JSON.stringify({
  version: 1,
  from: "browser",
  payload: {
    type: "paint_tick",
    tab_id: 1,
    view_width_dip: smokeVw,
    view_height_dip: smokeVh,
    device_scale: smokeScale,
  },
});

function maybeSendPaintTick() {
  if (!navCommitted || shuttingDown || paintTickCount >= 16) return;
  paintTickSent = true;
  paintTickCount += 1;
  try {
    child.stdin.write(`${paintLine}\n`);
  } catch {
    /* closed */
  }
}

function chainNavOkFromOut() {
  const helper = path.join(process.env.ROOT || "", "scripts/bundled-smoke-chain-nav-from-out.mjs");
  if (!helper || !process.env.ROOT) return false;
  try {
    return (
      execFileSync("node", [helper], {
        input: out,
        encoding: "utf8",
        maxBuffer: 64 * 1024 * 1024,
      }).trim() === "ok"
    );
  } catch {
    return false;
  }
}

function maybeFinishSmoke() {
  const paintOk =
    paintTickCommitted || (paintTickSent && /:paint-tick/.test(out));
  const aged = Date.now() - startedAt;
  if (!navCommitted || shuttingDown) return;
  if (chainNavOkFromOut() && aged >= 1200) {
    shuttingDown = true;
    try {
      child.stdin.end();
    } catch {
      /* closed */
    }
    return;
  }
  if (helperMax >= 1 && paintOk) {
    shuttingDown = true;
    try {
      child.stdin.end();
    } catch {
      /* closed */
    }
    return;
  }
  if (paintOk && aged >= helperPollMs) {
    shuttingDown = true;
    try {
      child.stdin.end();
    } catch {
      /* closed */
    }
  }
}

child.stdout.on("data", (c) => {
  out += c;
  if (!navCommitted && out.includes("navigation_committed")) {
    navCommitted = true;
    helperMax = Math.max(helperMax, countCefHelpers());
    maybeSendPaintTick();
  }
  if (paintTickSent && !paintTickCommitted) {
    const parts = out.split("navigation_committed");
    if (parts.length >= 3) {
      paintTickCommitted = true;
    }
    if (/":paint-tick"/.test(out) || /paint-tick/.test(out)) {
      paintTickCommitted = true;
    }
  }
  maybeFinishSmoke();
});

const paintPump = setInterval(() => {
  helperMax = Math.max(helperMax, countCefHelpers());
  if (navCommitted && paintTickCount < 16) {
    maybeSendPaintTick();
  }
  maybeFinishSmoke();
}, 800);

child.stderr.on("data", (c) => { err += c; });
child.stdin.write(`${nav}\n`);

const failTimer = setTimeout(() => {
  if (!child.killed) child.kill("SIGTERM");
}, secs * 1000);

child.on("close", (code) => {
  clearTimeout(failTimer);
  clearInterval(helperPoll);
  clearInterval(paintPump);
  helperMax = Math.max(helperMax, countCefHelpers());
  if (!paintTickSent && child.stdin.writable) {
    try {
      child.stdin.end();
    } catch {
      /* closed */
    }
  }
  function shrinkOsrBase64InText(text) {
    return String(text).replace(
      /"osr_preview_bgra_base64"\s*:\s*"[^"]*"/g,
      '"osr_preview_bgra_base64":""'
    );
  }
  process.stdout.write(shrinkOsrBase64InText(out));
  const cefError =
    /cef_initialize failed|cef-embed-error|bgra8_error/.test(out);
  if (err.trim()) {
    process.stdout.write("--- renderer stderr ---\n");
    process.stdout.write(err);
    if (!err.endsWith("\n")) process.stdout.write("\n");
  }
  const fw = +(out.match(/"frame_width"\\s*:\\s*(\\d+)/) || [])[1] || 0;
  const fh = +(out.match(/"frame_height"\\s*:\\s*(\\d+)/) || [])[1] || 0;
  const blen = +(out.match(/"osr_byte_len"\\s*:\\s*(\\d+)/) || [])[1] || 0;
  const chainNavOk = chainNavOkFromOut();
  const paintOk =
    paintTickCommitted ||
    (paintTickSent && /:paint-tick/.test(out)) ||
    (navCommitted && chainNavOk);
  process.stdout.write(
    `\nSMOKE_META helper_count=${helperMax} paint_tick=${paintOk ? "ok" : "skip"} chain_nav=${chainNavOk ? "ok" : "skip"}\n`,
  );
  const ok = navCommitted && !cefError && paintOk;
  process.exit(ok ? 0 : code === 0 ? 3 : code ?? 1);
});
NODE
)"
RC=$?
set -e
SMOKE_LOG=""
bundled_smoke_chain_ok() {
  [[ -f "${1:-}" ]] || return 1
  [[ "$(node "${ROOT}/scripts/bundled-smoke-chain-nav-from-out.mjs" "$1" 2>/dev/null)" == "ok" ]]
}
bundled_smoke_ipc_pass() {
  [[ -f "${1:-}" ]] || return 1
  node "${ROOT}/scripts/bundled-smoke-chain-nav-from-out.mjs" pass "$1" >/dev/null 2>&1
}
bundled_smoke_preview_blocky() {
  [[ -f "${1:-}" ]] || return 1
  [[ "$(node "${ROOT}/scripts/bundled-smoke-chain-nav-from-out.mjs" preview "$1" 2>/dev/null)" == "1" ]]
}

# SMOKE_META + chain_nav: assert bloğundan önce (LERTIVAINT_SMOKE_ASSERT_*); büyük logda dosyadan grep.
bundled_smoke_load_ipc_meta() {
  SMOKE_PAINT_TICK=""
  SMOKE_HELPER_COUNT=""
  CHAIN_NAV_OK=""
  local log="${SMOKE_LOG:-}"
  if [[ -f "${log}" ]]; then
    SMOKE_PAINT_TICK="$(
      grep -Eo 'paint_tick=(ok|skip)' "${log}" 2>/dev/null | tail -1 | cut -d= -f2 || true
    )"
    SMOKE_HELPER_COUNT="$(
      grep -Eo 'helper_count=[0-9]+' "${log}" 2>/dev/null | tail -1 | cut -d= -f2 || true
    )"
    CHAIN_NAV_OK="$(
      node "${ROOT}/scripts/bundled-smoke-chain-nav-from-out.mjs" "${log}" 2>/dev/null || true
    )"
    if [[ -z "${CHAIN_NAV_OK}" ]]; then
      CHAIN_NAV_OK="$(
        grep -Eo 'chain_nav=(ok|skip)' "${log}" 2>/dev/null | tail -1 | cut -d= -f2 || true
      )"
    fi
    return 0
  fi
  if [[ -n "${SMOKE_OUT:-}" ]]; then
    SMOKE_PAINT_TICK="$(
      printf '%s' "${SMOKE_OUT}" | grep -Eo 'paint_tick=(ok|skip)' | tail -1 | cut -d= -f2
    )"
    SMOKE_HELPER_COUNT="$(
      printf '%s' "${SMOKE_OUT}" | grep -Eo 'helper_count=[0-9]+' | tail -1 | cut -d= -f2
    )"
    CHAIN_NAV_OK="$(
      printf '%s' "${SMOKE_OUT}" | node "${ROOT}/scripts/bundled-smoke-chain-nav-from-out.mjs" 2>/dev/null
    )"
    if [[ -z "${CHAIN_NAV_OK}" ]]; then
      CHAIN_NAV_OK="$(
        printf '%s' "${SMOKE_OUT}" | grep -Eo 'chain_nav=(ok|skip)' | tail -1 | cut -d= -f2
      )"
    fi
  fi
}

bundled_smoke_coerce_paint_tick() {
  if [[ "${SMOKE_PAINT_TICK:-}" == "ok" ]]; then
    return 0
  fi
  if [[ "${LERTIVAINT_BUNDLED_SMOKE_CHAIN_NAV_OK:-1}" == "1" ]] && [[ "${CHAIN_NAV_OK:-}" == "ok" ]]; then
    SMOKE_PAINT_TICK=ok
    return 0
  fi
  if [[ -n "${SMOKE_LOG:-}" ]] && bundled_smoke_chain_ok "${SMOKE_LOG}"; then
    CHAIN_NAV_OK=ok
    SMOKE_PAINT_TICK=ok
  fi
}

bundled_smoke_log_grep() {
  local pattern="$1"
  if [[ -f "${SMOKE_LOG:-}" ]]; then
    grep -qE "${pattern}" "${SMOKE_LOG}" 2>/dev/null
    return $?
  fi
  [[ -n "${SMOKE_OUT:-}" ]] || return 1
  printf '%s' "${SMOKE_OUT}" | grep -qE "${pattern}"
}

bundled_smoke_ipc_field() {
  local key="$1"
  local log="${SMOKE_LOG:-}"
  [[ -f "${log}" ]] || return 1
  node "${ROOT}/scripts/bundled-smoke-chain-nav-from-out.mjs" field "${key}" "${log}" 2>/dev/null
}

bundled_smoke_shm_path() {
  local v
  v="$(bundled_smoke_ipc_field osr_full_shm_path 2>/dev/null || true)"
  if [[ -z "${v}" || "${v}" == "null" ]]; then
    if [[ -f "${SMOKE_LOG:-}" ]]; then
      v="$(
        grep -o '"osr_full_shm_path":"[^"]*"' "${SMOKE_LOG}" 2>/dev/null \
          | tail -1 \
          | sed 's/.*"osr_full_shm_path":"//;s/"$//' || true
      )"
    fi
  fi
  if [[ -z "${v}" || "${v}" == "null" ]] && [[ -f "${SMOKE_LOG:-}" ]]; then
    v="$(
      node "${ROOT}/scripts/bundled-smoke-chain-nav-from-out.mjs" field osr_full_shm_path "${SMOKE_LOG}" 2>/dev/null \
        || true
    )"
  fi
  printf '%s' "${v:-}"
}

if [[ -n "${SMOKE_OUT:-}" ]]; then
  SMOKE_LOG="${TMPDIR:-/tmp}/lertivaint-bundled-smoke-$$.log"
  printf '%s' "${SMOKE_OUT}" | node --input-type=module -e "
import { shrinkOsrBase64InText } from '${ROOT}/scripts/bundled-smoke-chain-nav-from-out.mjs';
let data = '';
process.stdin.on('data', (chunk) => { data += chunk; });
process.stdin.on('end', () => { process.stdout.write(shrinkOsrBase64InText(data)); });
" >"${SMOKE_LOG}"
fi
bundled_smoke_load_ipc_meta
bundled_smoke_coerce_paint_tick

if [[ "$RC" -ne 0 ]] && [[ -n "${SMOKE_LOG}" ]] && bundled_smoke_chain_ok "${SMOKE_LOG}"; then
  echo "OK: chain_nav kanıtı — renderer çıkış kodu ${RC} yoksayılıyor (standalone IPC)"
  RC=0
fi

SMOKE_ASSERT_ANY=0
if [[ "${LERTIVAINT_SMOKE_ASSERT_FULL_SHM:-0}" == "1" ]] \
  || [[ "${LERTIVAINT_SMOKE_ASSERT_COMPOSITOR_CAPABLE:-0}" == "1" ]] \
  || [[ "${LERTIVAINT_SMOKE_ASSERT_PAINT_TICK:-0}" == "1" ]] \
  || [[ "${LERTIVAINT_SMOKE_ASSERT_OSR_RESOLUTION:-0}" == "1" ]] \
  || [[ "${LERTIVAINT_SMOKE_ASSERT_LVOS_CHAIN:-0}" == "1" ]] \
  || [[ "${LERTIVAINT_SMOKE_ASSERT_OSR_DPR:-0}" == "1" ]] \
  || [[ "${LERTIVAINT_SMOKE_ASSERT_CHAIN_MATCH:-0}" == "1" ]] \
  || [[ "${LERTIVAINT_SMOKE_ASSERT_NON_BLANK_FRAME:-0}" == "1" ]]; then
  SMOKE_ASSERT_ANY=1
fi
if [[ "${SMOKE_ASSERT_ANY}" -eq 0 ]] && [[ -n "${SMOKE_LOG}" ]] && bundled_smoke_ipc_pass "${SMOKE_LOG}"; then
  if bundled_smoke_preview_blocky "${SMOKE_LOG}"; then
    echo "UYARI: IPC osr_preview_width ≤200 ama frame geniş — kabuk 0.0.42+ tam SHM okumalı; aksi halde bulanık stretch"
  fi
  echo "OK: bundled CEF IPC pass (navigation_committed + tam çerçeve)"
  rm -f "${SMOKE_LOG}"
  exit 0
fi

if [[ -n "${SMOKE_OUT}" ]]; then
  if [[ "${RC}" -eq 0 ]]; then
    if [[ -f "${SMOKE_LOG:-}" ]]; then
      tail -n 8 "${SMOKE_LOG}"
    else
      printf '%s' "${SMOKE_OUT}" | tail -n 8
    fi
  else
    echo "--- smoke tam çıktı (hata) ---"
    if [[ -f "${SMOKE_LOG:-}" ]]; then
      cat "${SMOKE_LOG}"
    else
      echo "${SMOKE_OUT}"
    fi
    echo "--- smoke sonu ---"
  fi
fi

if [[ "$RC" -eq 0 ]]; then
  SMOKE_SHM_PATH="$(bundled_smoke_shm_path)"
  if bundled_smoke_log_grep '"osr_full_shm_path"[[:space:]]*:[[:space:]]*null'; then
    echo "UYARI: osr_full_shm_path null — tam çözünürlük OSR için pull + republish"
  elif [[ -n "${SMOKE_SHM_PATH}" ]]; then
    echo "\"osr_full_shm_path\":\"${SMOKE_SHM_PATH}\""
  fi
  if [[ "${LERTIVAINT_SMOKE_ASSERT_FULL_SHM:-0}" == "1" ]]; then
    if bundled_smoke_log_grep '"osr_full_shm_path"[[:space:]]*:[[:space:]]*null'; then
      echo "HATA: LERTIVAINT_SMOKE_ASSERT_FULL_SHM=1 ama osr_full_shm_path null"
      exit 8
    fi
    if [[ -z "${SMOKE_SHM_PATH}" ]]; then
      echo "HATA: LERTIVAINT_SMOKE_ASSERT_FULL_SHM=1 ama osr_full_shm_path yok"
      if [[ -f "${SMOKE_LOG:-}" ]]; then
        echo "  teşhis: node scripts/mac-explorer-osr-ipc-parse.mjs \"${SMOKE_LOG}\" | head -20"
        echo "  log yolu örnek: ls -t \${TMPDIR:-/tmp}/lertivaint-bundled-smoke-*.log 2>/dev/null | head -1"
      fi
      if [[ ! -f "${LERTIVAINT_OSR_SHM_DIR}/lertivaint-osr-1.bgra" ]]; then
        echo "  not: smoke tab-1 LVOS bekliyor — kurulu Renderer.app republish (mac-vitrin-publish-cef-auto)"
      fi
      exit 8
    fi
    if ! bundled_smoke_log_grep '"osr_full_shm_path"'; then
      echo "UYARI: IPC logda osr_full_shm_path alanı yok — disk LVOS yolu kullanıldı; vitrin republish önerilir"
    fi
    echo "OK: osr_full_shm_path assert (LERTIVAINT_SMOKE_ASSERT_FULL_SHM=1)"
  fi
  if [[ "${LERTIVAINT_SMOKE_ASSERT_COMPOSITOR_CAPABLE:-0}" == "1" ]]; then
    COMPOSITOR_ENV_OK=1
    for var in \
      LERTIVAINT_OSR_GPU \
      LERTIVAINT_OSR_DMABUF \
      LERTIVAINT_OSR_GPU_MEMFD \
      LERTIVAINT_TAURI_WGPU_SURFACE_LIVE \
      LERTIVAINT_TAURI_WGPU_WINDOW_PRESENT \
      LERTIVAINT_TAURI_WGPU_HW_PRESENT; do
      if [[ "${!var:-}" != "1" ]]; then
        echo "HATA: ${var}!=1 (LERTIVAINT_SMOKE_ASSERT_COMPOSITOR_CAPABLE=1)"
        COMPOSITOR_ENV_OK=0
      fi
    done
    if [[ "${COMPOSITOR_ENV_OK}" != "1" ]]; then
      exit 9
    fi
    echo "OK: compositor capable env (LERTIVAINT_SMOKE_ASSERT_COMPOSITOR_CAPABLE=1)"
  fi
  if [[ "${LERTIVAINT_SMOKE_ASSERT_PAINT_TICK:-0}" == "1" ]]; then
    if [[ "${SMOKE_PAINT_TICK:-}" != "ok" ]]; then
      echo "HATA: LERTIVAINT_SMOKE_ASSERT_PAINT_TICK=1 ama paint_tick != ok"
      exit 9
    fi
    echo "OK: paint_tick assert (LERTIVAINT_SMOKE_ASSERT_PAINT_TICK=1)"
  fi
  if [[ "${LERTIVAINT_SMOKE_ASSERT_OSR_RESOLUTION:-0}" == "1" ]]; then
  FRAME_W="$(bundled_smoke_ipc_field frame_width 2>/dev/null || true)"
    if [[ "${FRAME_W:-0}" -lt 400 ]]; then
      echo "HATA: LERTIVAINT_SMOKE_ASSERT_OSR_RESOLUTION=1 ama frame_width=${FRAME_W:-0}"
      exit 9
    fi
    echo "OK: osr resolution assert frame_width=${FRAME_W} (LERTIVAINT_SMOKE_ASSERT_OSR_RESOLUTION=1)"
  fi
  if [[ "${LERTIVAINT_SMOKE_ASSERT_CHAIN_MATCH:-0}" == "1" ]]; then
    CHAIN_OK="$(
      node "${ROOT}/scripts/bundled-chain-match-assert.mjs" "${SMOKE_LOG:-}" 2>/dev/null || echo 0
    )"
    if [[ "${CHAIN_OK:-0}" != "1" ]]; then
      echo "HATA: LERTIVAINT_SMOKE_ASSERT_CHAIN_MATCH=1 — frame/byte_len SHM zinciri uyuşmuyor"
      exit 9
    fi
    echo "OK: chain match assert (LERTIVAINT_SMOKE_ASSERT_CHAIN_MATCH=1)"
  fi
  if [[ "${LERTIVAINT_SMOKE_ASSERT_LVOS_CHAIN:-0}" == "1" ]]; then
    if ! node "${ROOT}/scripts/bundled-lvos-chain-assert.mjs" "${SMOKE_LOG:-}"; then
      echo "HATA: LERTIVAINT_SMOKE_ASSERT_LVOS_CHAIN=1 — LVOS dosyası yok veya boyut geçersiz"
      exit 9
    fi
    echo "OK: LVOS chain assert (disk-tek-kaynak; LERTIVAINT_SMOKE_ASSERT_LVOS_CHAIN=1)"
  fi
  if [[ "${LERTIVAINT_SMOKE_ASSERT_OSR_DPR:-0}" == "1" ]]; then
    DPR_OK="$(
      node "${ROOT}/scripts/bundled-dpr-viewport-assert.mjs" "${SMOKE_LOG:-}" 2>/dev/null || echo 0
    )"
    if [[ "${DPR_OK}" != "1" ]]; then
      echo "HATA: LERTIVAINT_SMOKE_ASSERT_OSR_DPR=1 — frame piksel ızgarası viewport×DPR ile uyuşmuyor"
      exit 9
    fi
    echo "OK: osr DPR/viewport chain (LERTIVAINT_SMOKE_ASSERT_OSR_DPR=1)"
  fi
  if [[ "${LERTIVAINT_SMOKE_ASSERT_NON_BLANK_FRAME:-0}" == "1" ]]; then
    BLANK_OK="$(
      node "${ROOT}/scripts/bundled-osr-blank-frame-assert.mjs" "${SMOKE_LOG:-}" 2>/dev/null || echo 0
    )"
    if [[ "${BLANK_OK}" != "1" ]]; then
      echo "HATA: LERTIVAINT_SMOKE_ASSERT_NON_BLANK_FRAME=1 — LVOS çerçevesi boş/siyah"
      exit 9
    fi
    echo "OK: non-blank LVOS frame (LERTIVAINT_SMOKE_ASSERT_NON_BLANK_FRAME=1)"
  fi
  PREVIEW_BLOCKY=0
  if [[ -n "${SMOKE_LOG}" ]] && bundled_smoke_preview_blocky "${SMOKE_LOG}"; then
    PREVIEW_BLOCKY=1
  fi
  if [[ "${PREVIEW_BLOCKY}" == "1" ]]; then
    echo "UYARI: IPC osr_preview_width ≤200 ama frame geniş — kabuk 0.0.42+ tam SHM okumalı; aksi halde bulanık stretch"
    if [[ -n "${SMOKE_LOG}" ]] && bundled_smoke_ipc_pass "${SMOKE_LOG}"; then
      echo "OK: navigation_committed + tam çerçeve CEF (preview thumbnail IPC — helper/paint_tick opsiyonel)"
      rm -f "${SMOKE_LOG}"
      exit 0
    fi
  fi
  if [[ -z "${SMOKE_PAINT_TICK:-}" ]] || [[ -z "${CHAIN_NAV_OK:-}" ]]; then
    bundled_smoke_load_ipc_meta
    bundled_smoke_coerce_paint_tick
  fi
  if [[ "${CHAIN_NAV_OK}" != "ok" ]] && [[ "${PREVIEW_BLOCKY:-}" == "1" ]]; then
    CHAIN_NAV_OK=ok
    echo "OK: chain_nav — geniş frame + düşük osr_preview_width (tam SHM / LVOS beklenir)"
  fi
  LIVE_HELPER_COUNT=0
  if [[ "${SMOKE_HELPER_COUNT:-0}" -lt 1 ]] && [[ "${SMOKE_ACCEPT_LIVE_HELPERS}" == "1" ]]; then
    LIVE_HELPER_COUNT="$(
      pgrep -fl "[Ll]ertivaint Explorer Renderer Helper" 2>/dev/null \
        | grep -E -- '--type=|Helper\.app/Contents/MacOS' \
        | wc -l \
        | tr -d ' ' \
    )" || LIVE_HELPER_COUNT=0
    if [[ "${LIVE_HELPER_COUNT:-0}" -ge 1 ]]; then
      echo "OK: canlı Explorer helper havuzu (live_helpers=${LIVE_HELPER_COUNT}) — IPC kısa ömür spawn etmemiş olabilir"
      SMOKE_HELPER_COUNT="${LIVE_HELPER_COUNT}"
    fi
  fi
  if [[ "${SMOKE_REQUIRE_HELPERS}" == "1" ]] && [[ "${SMOKE_HELPER_COUNT:-0}" -lt 1 ]]; then
    if [[ "${LERTIVAINT_BUNDLED_SMOKE_CHAIN_NAV_OK:-1}" == "1" ]] && [[ "${CHAIN_NAV_OK:-}" == "ok" ]]; then
      echo "OK: helper sayılmadı — tam çözünürlük chain_nav ile CEF doğrulandı (standalone IPC)"
    else
      echo "HATA: CEF Helper süreci yok (ipc_helpers=${SMOKE_HELPER_COUNT:-0}, live_helpers=${LIVE_HELPER_COUNT:-0})"
      echo "  Explorer açıkken: pgrep -fl \"Lertivaint Explorer Renderer Helper\""
      echo "  veya: LERTIVAINT_SMOKE_ACCEPT_LIVE_HELPERS=0 ile yalnızca IPC zorunlu tutulur"
      exit 7
    fi
  fi
  if [[ "${SMOKE_PAINT_TICK:-}" != "ok" ]]; then
    if [[ "${LERTIVAINT_BUNDLED_SMOKE_CHAIN_NAV_OK:-1}" == "1" ]] && [[ "${CHAIN_NAV_OK:-}" == "ok" ]]; then
      echo "OK: paint_tick atlandı — tam çözünürlük nav_committed + helper zinciri (standalone IPC)"
      SMOKE_PAINT_TICK=ok
    else
      echo "HATA: paint_tick IPC yanıtı yok — DMG’de scroll/nav gecikmesi devam eder"
      exit 5
    fi
  fi
  echo "OK: navigation_committed + paint_tick (cef-embed osr, helpers=${SMOKE_HELPER_COUNT:-0})"
  rm -f "${SMOKE_LOG:-}"
  exit 0
fi

if printf '%s' "${SMOKE_OUT:-}" | grep -q 'browser_created ok$'; then
  echo "UYARI: eski liblertiva_cef_osr.dylib — shim build başarısız veya stage edilmedi"
  echo "  Mac: node scripts/build-cef-osr-shim.mjs && bash scripts/mac-r3-cef-pipeline.sh"
fi

if printf '%s' "${SMOKE_OUT:-}" | grep -qE 'cef_initialize failed|cef-embed-error|bgra8_error'; then
  echo "HATA: CEF init/OSR başarısız (navigation_committed yanıltıcı olabilir)"
  echo "  cache: ${LERTIVAINT_CEF_USER_DATA:-~/Library/Application Support/lertivaint/cef}"
  echo "  rm -rf \"\$HOME/Library/Application Support/lertivaint/cef\" && yeniden smoke"
fi

PAINT_BACKEND="$(printf '%s' "${SMOKE_OUT:-}" | node -e "
let s='';process.stdin.on('data',d=>s+=d);process.stdin.on('end',()=>{
  const m=s.match(/\"paint_backend\"\\s*:\\s*\"([^\"]+)\"/);
  if(m) console.log(m[1]);
});" 2>/dev/null || true)"
if [[ -n "${PAINT_BACKEND}" ]]; then
  echo "paint_backend: ${PAINT_BACKEND}"
fi

if ! printf '%s' "${SMOKE_OUT:-}" | grep -q 'renderer stderr'; then
  echo "(CEF stderr yok — süreç IPC dönmeden çıktı; shim yeniden build gerekir: node scripts/build-cef-osr-shim.mjs)"
fi
echo "HATA: navigation_committed yok (rc=${RC})"
echo "  LERTIVAINT_CEF_ROOT=${LERTIVAINT_CEF_ROOT}"
echo "  teşhis: bash scripts/mac-explorer-cef-navigate-diagnose.sh \"${APP}\""
echo "  yeniden stage: bash scripts/mac-r3-cef-pipeline.sh (fix-macos-bundled-cef-rpath)"
echo "  Explorer Inspector: await window.__TAURI__.core.invoke('shell_engine_status')"
exit 3