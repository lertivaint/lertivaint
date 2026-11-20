#!/usr/bin/env bash
# Yazdırır: GitHub orphan BuildFailed sonrası insanın yapması gerekenler (#925 deploy zinciri).
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

echo "=== GHA orphan / deploy zinciri kontrol listesi ==="
echo "Repo: lertivaint/lertivaint"
echo "Orphan workflow id: 417438317 (path BuildFailed, state deleted)"
echo ""
echo "1) GitHub → Settings → Actions → General → Actions KAPAT → Kaydet → tekrar AÇ"
echo "2) main'e küçük push veya merge sonrası Actions'ta 'push-health' run'ı arayın"
echo "   Yeşil push-health → 'deploy' workflow_run ile gelmeli"
echo "3) Hâlâ yalnızca 0sn startup_failure görüyorsanız:"
echo "   Actions → push-health → Run workflow (branch main)"
echo "   veya Actions → deploy → Run workflow"
echo "   (Cloud agent token dispatch edemez — 403 normal)"
echo "4) Support: orphan purge için workflow id 417438317 — docs/GHA_STARTUP_FAILURE.md"
echo ""
echo "Mac Explorer (git pull Applications'ı güncellemez):"
echo "  cd ~/lertivaint && git pull origin main"
echo "  bash scripts/mac-vitrin-publish-and-osr-smoke.sh \"/Applications/Lertivaint Explorer.app\""
echo ""

if command -v gh >/dev/null 2>&1 && gh auth status -h github.com &>/dev/null; then
  echo "--- gh API (varsa) ---"
  if gh api "repos/lertivaint/lertivaint/actions/workflows/417438317" 2>/dev/null | head -c 400; then
    echo ""
  else
    echo "(orphan API yanıt yok veya erişim yok)"
  fi
  echo ""
  echo "Son main push run'ları:"
  gh run list --branch main --limit 5 2>/dev/null || true
fi