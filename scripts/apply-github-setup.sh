#!/usr/bin/env bash
set -euo pipefail

REPO="${REPO:-${GITHUB_REPOSITORY:-lertivaint/lertivaint}}"

if [ -z "${GH_TOKEN:-}" ]; then
  echo "GH_TOKEN required"
  exit 1
fi

echo "Applying GITHUB_SETUP to ${REPO}"

REPO_PATCH="$(mktemp)"
cat > "$REPO_PATCH" <<'EOF'
{
  "allow_auto_merge": true,
  "delete_branch_on_merge": true
}
EOF

gh api -X PATCH "repos/${REPO}" --input "$REPO_PATCH" \
  && echo "OK: repo flags (allow_auto_merge, delete_branch_on_merge)" \
  || echo "WARN: repo PATCH"
rm -f "$REPO_PATCH"

ENV_JSON="$(mktemp)"
echo '{"wait_timer":0}' > "$ENV_JSON"
gh api -X PUT "repos/${REPO}/environments/production" --input "$ENV_JSON" \
  && echo "OK: production environment" \
  || echo "WARN: production environment"
rm -f "$ENV_JSON"

for spec in "cursor-agent:7057ff:Cursor cloud agent automation" "dependencies:0366d6:Dependency updates"; do
  IFS=':' read -r name color desc <<< "$spec"
  gh api -X POST "repos/${REPO}/labels" \
    -f "name=${name}" -f "color=${color}" -f "description=${desc}" \
    && echo "OK: label ${name}" \
    || echo "INFO: label ${name} (exists or denied)"
done

PROTECTION_JSON="$(mktemp)"
cat > "$PROTECTION_JSON" <<'EOF'
{
  "required_status_checks": {
    "strict": true,
    "contexts": ["check"]
  },
  "enforce_admins": false,
  "required_pull_request_reviews": null,
  "restrictions": null,
  "allow_auto_merge": true,
  "required_linear_history": false,
  "allow_force_pushes": false,
  "allow_deletions": false
}
EOF

if gh api -X PUT "repos/${REPO}/branches/main/protection" --input "$PROTECTION_JSON" 2>/dev/null; then
  echo "OK: main branch protection"
else
  echo "WARN: branch protection — ücretsiz *private* repoda GitHub Pro gerekebilir; CI + auto-merge-cursor yine çalışır"
fi
rm -f "$PROTECTION_JSON"

VERIFY="$(gh api "repos/${REPO}" --jq '{allow_auto_merge, delete_branch_on_merge}')"
echo "$VERIFY"

DELETE="$(echo "$VERIFY" | jq -r '.delete_branch_on_merge')"
AUTO="$(echo "$VERIFY" | jq -r '.allow_auto_merge')"

if [ "$DELETE" = "true" ]; then
  if [ "$AUTO" = "true" ]; then
    echo "SUCCESS: tüm repo bayrakları açık"
    exit 0
  fi
  echo "::warning::delete_branch_on_merge=true ama allow_auto_merge=false — Settings → General → Allow auto-merge'i elle açın"
  echo "PARTIAL_SUCCESS"
  exit 0
fi

echo "::error::delete_branch_on_merge uygulanamadı — REPO_ADMIN_PAT izinlerini kontrol edin (Administration)"
exit 1
