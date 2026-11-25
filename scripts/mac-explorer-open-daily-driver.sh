#!/usr/bin/env bash
# Intel gömülü dmg günlük sürücü — enforce-on / seatbelt-off renderer ölümünü önler (0.0.43).
# Kalıcı ürün düzeltmesi: PR #1276 + yeni build; bu script geçiş süreci içindir.
set -euo pipefail
APP="${1:-/Applications/Lertivaint Explorer.app}"
export LERTIVAINT_SANDBOX_ENFORCE=0
export LERTIVAINT_PRODUCTION_SANDBOX=0
exec open -a "${APP}"