#!/usr/bin/env bash
# Kurulu .app — CEF manifest JSON + Framework (Rust runtime_ready ile aynı yollar).
set -euo pipefail
APP="${1:-/Applications/Lertivaint Explorer.app}"
RES="${APP}/Contents/Resources/macos-beta-cef-resources"
MAN="${RES}/cef-bundle-manifest.json"

echo "=== mac-explorer-shell-engine-diag ==="
echo "app: ${APP}"

if [[ ! -f "${MAN}" ]]; then
  echo "HATA: ${MAN} yok — iframe modu beklenir."
  exit 1
fi

if command -v node >/dev/null 2>&1; then
  if ! node -e "
    const fs = require('fs');
  const p = process.argv[1];
    JSON.parse(fs.readFileSync(p, 'utf8'));
  " "${MAN}" 2>/dev/null; then
    echo "HATA: cef-bundle-manifest.json geçersiz JSON (shim var renderer yok → sondaki virgül)"
    echo "  git pull origin main && bash scripts/mac-vitrin-publish-cef-auto.sh"
    exit 4
  fi
  node -e "
    const fs = require('fs');
    const p = process.argv[1];
    const m = JSON.parse(fs.readFileSync(p, 'utf8'));
    console.log('manifest JSON: ok');
    console.log('  staged=', m.staged, 'cef_framework_embedded=', m.cef_framework_embedded);
    console.log('  shim=', m.shim_dylib_relative ?? '(yok)');
    console.log('  renderer=', m.explorer_renderer_relative ?? '(yok)');
  " "${MAN}"
else
  grep -E '"staged"|"cef_framework_embedded"' "${MAN}" || true
fi

FW="${RES}/Frameworks/Chromium Embedded Framework.framework"
echo ""
echo "framework: ${FW}"
if [[ ! -d "${FW}" ]]; then
  echo "HATA: Framework yok"
  exit 2
fi
ls -la "${FW}" | head -8
if [[ -f "${FW}/Chromium Embedded Framework" ]]; then
  echo "OK: top-level Chromium Embedded Framework binary/symlink"
elif [[ -d "${FW}/Versions" ]]; then
  echo "OK: Versions/ layout"
else
  echo "UYARI: beklenmedik framework düzeni (yine de embedded stage dolu olabilir)"
fi

echo ""
echo "Explorer açıkken Web Inspector (zsh değil):"
echo "  await window.__TAURI__.core.invoke('shell_engine_status')"
echo "  cef_runtime_ready=true ve content_mode=osr_renderer beklenir."
echo "Gezinme: üst omnibox → https://example.com (NTP ortası Git değil)."
echo "Ön kontrol: bash scripts/mac-explorer-bundled-renderer-smoke.sh \"${APP}\""