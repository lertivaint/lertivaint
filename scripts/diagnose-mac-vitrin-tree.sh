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

SHELL_FIX_WAVE=""
if [[ -f apps/explorer-desktop/src-tauri/src/lib.rs ]]; then
  SHELL_FIX_WAVE="$(grep 'EXPLORER_SHELL_FIX_WAVE:' apps/explorer-desktop/src-tauri/src/lib.rs 2>/dev/null | sed -n 's/.*= "\([^"]*\)".*/\1/p' | head -1)"
fi
echo "shell_fix_wave (kaynak): ${SHELL_FIX_WAVE:-yok}"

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
  ORIGIN_WAVE="$(git show origin/main:apps/explorer-desktop/src-tauri/src/lib.rs 2>/dev/null | sed -n 's/.*EXPLORER_SHELL_FIX_WAVE.*= "\([^"]*\)".*/\1/p' | head -1)"
    echo "origin/main Cargo version: ${ORIGIN_CARGO}"
  if [[ -n "${ORIGIN_WAVE}" ]]; then
    echo "origin/main shell_fix_wave: ${ORIGIN_WAVE}"
  fi
  if [[ -n "${ORIGIN_WAVE}" ]] && [[ -n "${SHELL_FIX_WAVE}" ]] && [[ "${SHELL_FIX_WAVE}" != "${ORIGIN_WAVE}" ]]; then
    echo ""
    echo "UYARI: yerel dalga ${SHELL_FIX_WAVE} — origin/main ${ORIGIN_WAVE}. Bulanık OSR = eski kabuk."
    echo "      git pull origin main && ./scripts/mac-vitrin-publish-cef-auto.sh"
  fi
  if [[ "${BEHIND}" != "?" ]] && [[ "${BEHIND}" != "0" ]] && [[ "${ORIGIN_CARGO}" != "${CARGO_VER}" ]]; then
    echo ""
    echo "HATA: origin/main kabuk v${ORIGIN_CARGO} — sen hâlâ v${CARGO_VER} derliyorsun (${BEHIND} commit geride)."
    echo "      mac-vitrin-publish-auto önce main sync yapar; sync sonrası hâlâ v${CARGO_VER} görüyorsan: git pull origin main"
    echo "      Beklenen şerit: Premium · v${ORIGIN_CARGO} · ${ORIGIN_WAVE:-?}"
    exit 5
  fi
    if [[ "${ORIGIN_CARGO}" == "0.0.17" ]] && git merge-base --is-ancestor origin/main HEAD 2>/dev/null; then
      echo ""
      echo "NOT: origin/main hâlâ v0.0.17 (#813). #814 merge bekleniyor (auto-merge CI)."
      echo "     Şimdilik test DMG:"
      echo "       git fetch origin cursor/explorer-persist-osr-iframe-7ba5"
      echo "       git checkout cursor/explorer-persist-osr-iframe-7ba5"
      echo "       MAC_VITRIN_SKIP_MAIN_SYNC=1 ./scripts/mac-vitrin-publish-auto.sh"
    fi
  else
    echo "origin/main yok — remote doğru mu? (örn. git@github.com:lertivaint/lertivaint.git)"
  fi
else
  echo "git worktree değil"
fi

if [[ -z "${SHELL_FIX_WAVE}" ]] && [[ "${CARGO_VER}" == "0.0.17" ]]; then
  echo ""
  echo "HATA: Bu ağaç v0.0.17 ve çoklu sekme düzeltmesi (#814) YOK — publish aynı kabuğu üretir."
  echo "      git pull origin main; Cargo.toml ≥0.0.19 ve shell_fix_wave 0.0.19-iframe-fastpath önerilir."
  echo "      Şu anki HEAD muhtemelen 3cb4566b (#813) — + çalışmaz."
  exit 4
fi

if [[ "${SHELL_FIX_WAVE}" == "0.0.19-iframe-fastpath" ]]; then
  echo ""
  echo "HATA: v0.0.19-iframe-fastpath — Big Sur vitrin'de NTP/sekme kırık (#817 / v0.0.20-wk-ntp-tabs gerekli)."
  echo "      git pull origin main   (veya MAC_VITRIN_SKIP_MAIN_SYNC=1 ile cursor/explorer-wk-ntp-tabs-7ba5)"
  if [[ "${ALLOW_VITRIN_OLD_SHELL:-}" != "1" ]]; then
    exit 6
  fi
  echo "      ALLOW_VITRIN_OLD_SHELL=1 — eski kabuk yine de yayınlanacak (önerilmez)."
fi

if [[ "${CARGO_VER}" == "0.0.18" ]] && [[ "${SHELL_FIX_WAVE}" == "0.0.18-multi-tab" ]]; then
  echo ""
  echo "UYARI: v0.0.18-multi-tab — git pull origin main → v0.0.20-wk-ntp-tabs."
fi

if [[ "${CARGO_VER}" != "${MANIFEST_VER}" ]] && [[ "${MANIFEST_VER}" != "?" ]]; then
  echo ""
  echo "HATA: Yerel kabuk ${CARGO_VER}, vitrin metadata ${MANIFEST_VER} — publish 0.0.x eski dmg yükler."
  echo "Düzelt: git checkout main && git pull origin main"
  echo "       ./scripts/diagnose-mac-vitrin-tree.sh   (tekrar — sürümler eşleşmeli)"
  exit 1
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
echo "      Tab-limit / tek sekme: ./scripts/mac-explorer-reset-shell-state.sh (persist: ~/Library/Application Support/lertivaint/profiles/default/shell-state.json)"
echo "      Kurulumda şeritte: Premium · v${CARGO_VER} · ${SHELL_FIX_WAVE:-?} görünmeli."
echo "UYARI: mac-vitrin-publish-auto her seferinde origin/main çeker — fix main'e merge olmadan publish işe yaramaz."
if [[ "$(uname -s)" == "Darwin" ]] && ! bash "${ROOT}/scripts/playwright-smoke-available.sh" 2>/dev/null; then
  echo "Not: Playwright smoke bu Mac'te atlanır (Big Sur/altı) — preflight static contract; smoke Linux CI'da."
fi