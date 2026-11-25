#!/usr/bin/env bash
# Intel gömülü dmg günlük sürücü — eski build geçişi (macOS `open` env aktarmaz; yeni kabuk boot’ta uygular).
# Yerel build sonrası: bash scripts/mac-explorer-apply-local-build.sh
set -euo pipefail
APP="${1:-/Applications/Lertivaint Explorer.app}"
# İnce ayar / operatör: yalnızca açık env set edildiğinde child’a benzer kısıt (çoğu kurulumda no-op).
export LERTIVAINT_SANDBOX_ENFORCE=0
export LERTIVAINT_PRODUCTION_SANDBOX=0
exec open -a "${APP}"