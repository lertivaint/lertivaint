#!/usr/bin/env bash
# Mac vitrin publish öncesi — hangi sürümün derleneceğini gösterir.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

CARGO_VER="$(grep '^version' apps/explorer-desktop/src-tauri/Cargo.toml 2>/dev/null | head -1 | sed 's/.*"\(.*\)".*/\1/' || echo '?')"
MANIFEST_VER="$(node -e "
  try {
    const m = require('./deploy/lertivault-xyz/releases/manifest.json');
    console.log(m.product?.vitrinProductVersion ?? '?');
  } catch { console.log('?'); }
" 2>/dev/null || echo '?')"

echo "=== diagnose-mac-vitrin-tree ==="
echo "pwd: $ROOT"
echo "Cargo.toml version:     ${CARGO_VER}"
echo "manifest vitrinProduct: ${MANIFEST_VER}"

if command -v git >/dev/null 2>&1 && git rev-parse --is-inside-work-tree &>/dev/null; then
  echo "branch: $(git branch --show-current 2>/dev/null || echo '?')"
  echo "HEAD:   $(git log -1 --oneline 2>/dev/null || echo '?')"
  echo "remote:"
  git remote -v 2>/dev/null | sed 's/^/  /' || true
  git fetch origin main 2>/dev/null || echo "  (git fetch origin main başarısız — ağ veya remote)"
  if git rev-parse origin/main &>/dev/null 2>&1; then
    BEHIND="$(git rev-list --count HEAD..origin/main 2>/dev/null || echo '?')"
    AHEAD="$(git rev-list --count origin/main..HEAD 2>/dev/null || echo '?')"
    echo "origin/main: $(git log -1 --oneline origin/main 2>/dev/null)"
    echo "behind origin/main: ${BEHIND}  ahead: ${AHEAD}"
    ORIGIN_CARGO="$(git show origin/main:apps/explorer-desktop/src-tauri/Cargo.toml 2>/dev/null | grep '^version' | head -1 | sed 's/.*"\(.*\)".*/\1/' || echo '?')"
    echo "origin/main Cargo version: ${ORIGIN_CARGO}"
  else
    echo "origin/main yok — remote doğru mu? (örn. git@github.com:lertivaint/lertivaint.git)"
  fi
else
  echo "git worktree değil"
fi

if [[ "${CARGO_VER}" != "${MANIFEST_VER}" ]] && [[ "${MANIFEST_VER}" != "?" ]]; then
  echo ""
  echo "HATA: Yerel kabuk ${CARGO_VER}, vitrin metadata ${MANIFEST_VER} — publish 0.0.x eski dmg yükler."
  echo "Düzelt: git checkout main && git pull origin main"
  echo "       ./scripts/diagnose-mac-vitrin-tree.sh   (tekrar — sürümler eşleşmeli)"
  exit 1
fi

TAB_CHROME="apps/explorer-desktop/ui/shell-chrome.js"
if [[ -f "${TAB_CHROME}" ]] && ! grep -q 'tab-favicon' "${TAB_CHROME}" 2>/dev/null; then
  echo ""
  echo "UYARI: çoklu sekme / + düzeltmesi bu HEAD'de yok (shell-chrome.js tab-favicon yok)."
  echo "       mac-vitrin-publish-auto önce main'e çeker — önce: git pull origin main"
  echo "       beklenen: fix(explorer): Chrome-style tab strip (PR #811)"
  exit 2
fi

SHELL_ACTIONS="apps/explorer-desktop/ui/shell-actions-registry.js"
if [[ ! -f "${SHELL_ACTIONS}" ]]; then
  echo ""
  echo "UYARI: ${SHELL_ACTIONS} yok — bu ağaçta yıldız / + / overflow eylem düzeltmesi yok (v0.0.14, PR #799)."
  echo "       Şu an derleyeceğiniz DMG yalnızca ⋮ menü açılır (v0.0.13) seviyesinde kalır."
  echo "       GitHub'da #799'u main'e merge edin, sonra: ./scripts/mac-sync-main-for-vitrin.sh"
  exit 2
fi

echo ""
echo "OK: kabuk sürümü vitrin ile uyumlu; bookmark/shell-action dosyaları mevcut; publish çalıştırılabilir."
if [[ "$(uname -s)" == "Darwin" ]] && ! bash "${ROOT}/scripts/playwright-smoke-available.sh" 2>/dev/null; then
  echo "Not: Playwright smoke bu Mac'te atlanır (Big Sur/altı) — preflight static contract; smoke Linux CI'da."
fi