#!/usr/bin/env bash
# Bizim vitrin hattı — Mac'te build + manifest + lertivault.xyz deploy (GitHub Release gerekmez).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

VERSION="$(
  grep '^version' apps/explorer-desktop/src-tauri/Cargo.toml | head -1 | sed 's/.*"\(.*\)".*/\1/'
)"
echo "[publish-vitrin-macos] Cargo.toml sürüm: ${VERSION}"
echo "[publish-vitrin-macos] Beklenen çıktı: dist/Lertivaint_Explorer_${VERSION}_unsigned_*.dmg"

if [[ "${SKIP_EXPLORER_PREFLIGHT:-}" != "1" ]]; then
  bash "${ROOT}/scripts/explorer-publish-preflight.sh"
fi

VITRIN_EXPECTED="$(node -e "
  const m = require('./deploy/lertivault-xyz/releases/manifest.json');
  process.stdout.write(m.product?.vitrinProductVersion ?? '');
" 2>/dev/null || true)"
if [[ -n "${VITRIN_EXPECTED}" ]] && [[ "${VERSION}" != "${VITRIN_EXPECTED}" ]]; then
  if [[ "${ALLOW_VITRIN_VERSION_MISMATCH:-}" != "1" ]]; then
    echo "[publish-vitrin-macos] HATA: Cargo.toml ${VERSION} ≠ vitrinProductVersion ${VITRIN_EXPECTED}"
    echo "  git checkout main && git pull origin main"
    echo "  ./scripts/diagnose-mac-vitrin-tree.sh"
    echo "  Bilerek eski sürüm: ALLOW_VITRIN_VERSION_MISMATCH=1 ./scripts/publish-vitrin-macos-unsigned.sh"
    exit 1
  fi
  echo "[publish-vitrin-macos] UYARI: ALLOW_VITRIN_VERSION_MISMATCH=1 — ${VERSION} yayınlanıyor (vitrin ${VITRIN_EXPECTED})"
fi

if command -v git >/dev/null 2>&1 && git rev-parse --is-inside-work-tree &>/dev/null; then
  git fetch origin main 2>/dev/null || true
  if git rev-parse origin/main &>/dev/null; then
    BEHIND="$(git rev-list --count HEAD..origin/main 2>/dev/null || echo 0)"
    if [[ "${BEHIND}" -gt 0 ]]; then
      echo "[publish-vitrin-macos] origin/main'den ${BEHIND} commit geride"
      if [[ "${ALLOW_BEHIND_MAIN:-}" != "1" ]]; then
        echo "[publish-vitrin-macos] HATA: önce main ile senkron"
        echo "  ./scripts/mac-sync-main-for-vitrin.sh"
        echo "  veya ALLOW_BEHIND_MAIN=1 (önerilmez)"
        exit 1
      fi
    fi
  fi
fi

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "[publish-vitrin-macos] macOS gerekli — build bu makinede çalışmaz"
  echo "  Alternatif: .dmg hazırsa → node scripts/stage-vitrin-macos-release.mjs <dosya.dmg>"
  exit 1
fi

if [[ "${REQUIRE_CEF_STAGED:-}" == "1" ]]; then
  bash scripts/stage-macos-cef-for-bundle.sh
  if ! grep -q '"staged": true' dist/macos-beta-cef-resources/cef-bundle-manifest.json 2>/dev/null; then
    echo "[publish-vitrin-macos] HATA: REQUIRE_CEF_STAGED=1 ama CEF stage yok."
    echo "  ./scripts/mac-r3-cef-pipeline.sh"
    exit 1
  fi
fi

bash scripts/package-macos-unsigned-dmg.sh
DMG=$(ls -1 dist/*.dmg 2>/dev/null | head -1)
if [[ -z "${DMG}" ]]; then
  echo "[publish-vitrin-macos] dist/*.dmg bulunamadı"
  exit 1
fi

node scripts/stage-vitrin-macos-release.mjs "${DMG}"

if [[ -n "${LERTIVAULT_SSH:-}" ]]; then
  ./scripts/deploy-lertivault-xyz.sh
  echo "[publish-vitrin-macos] canlı kontrol (isteğe bağlı): node scripts/verify-live-vitrin-releases.mjs"
else
  echo "[publish-vitrin-macos] LERTIVAULT_SSH yok — deploy için:"
  echo "  LERTIVAULT_SSH=root@HOST LERTIVAULT_PORT=23422 LERTIVAULT_SSH_IDENTITY=~/.ssh/key ./scripts/deploy-lertivault-xyz.sh"
  echo "  veya repo commit + agent deploy"
fi

echo "[publish-vitrin-macos] ok → ${DMG}"
if [[ "${DMG}" != *"${VERSION}"* ]]; then
  echo "[publish-vitrin-macos] UYARI: dmg adında ${VERSION} yok — git pull yaptığınızdan emin olun."
fi

if [[ "${SKIP_LOCAL_INSTALL:-}" != "1" ]] && [[ -x "${ROOT}/scripts/mac-explorer-apply-local-build.sh" ]]; then
  echo ""
  echo "[publish-vitrin-macos] yerel kurulum (pack/ → Applications, tırnaklı yol):"
  if ! bash "${ROOT}/scripts/mac-explorer-apply-local-build.sh"; then
    echo "[publish-vitrin-macos] UYARI: yerel kurulum başarısız — elle:"
    echo "  bash scripts/mac-explorer-apply-local-build.sh"
    echo "  YANLIŞ: cp -R pack/Lertivaint Explorer.app ...  (boşluksuz — iki dosya sanır)"
    echo "  DOĞRU: bash scripts/mac-explorer-apply-local-build.sh"
  fi
fi