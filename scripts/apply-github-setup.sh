#!/usr/bin/env bash
set -euo pipefail

REPO="${REPO:-${GITHUB_REPOSITORY:-lertivaint/lertivaint}}"

if [ -z "${GH_TOKEN:-}" ]; then
  echo "GH_TOKEN required"
  exit 1
fi

echo "Applying GITHUB_SETUP to ${REPO}"

gh api -X PATCH "repos/${REPO}" \
  -f allow_auto_merge=true \
  -f delete_branch_on_merge=true \
  && echo "OK: allow_auto_merge, delete_branch_on_merge" \
  || echo "WARN: repo PATCH (need admin or REPO_ADMIN_PAT)"

gh api -X PUT "repos/${REPO}/environments/production" \
  -f wait_timer=0 \
  && echo "OK: production environment" \
  || echo "WARN: production environment"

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

gh api -X PUT "repos/${REPO}/branches/main/protection" --input "$PROTECTION_JSON" \
  && echo "OK: main branch protection" \
  || echo "WARN: branch protection (optional until admin token)"

rm -f "$PROTECTION_JSON"

VERIFY="$(gh api "repos/${REPO}" --jq '{allow_auto_merge, delete_branch_on_merge}')"
echo "$VERIFY"
if echo "$VERIFY" | jq -e '.allow_auto_merge == true and .delete_branch_on_merge == true' >/dev/null; then
  echo "SUCCESS: core repo flags enabled"
  exit 0
fi

echo "::error::Admin ayarlar uygulanamadı. Repo secret REPO_ADMIN_PAT ekleyip apply-github-setup workflow'unu çalıştırın (docs/GITHUB_SETUP.md)."
exit 1
