#!/usr/bin/env node
import { execSync } from "node:child_process";
import { existsSync } from "node:fs";

if (existsSync("Cargo.toml")) {
  execSync("cargo fmt --all -- --check", { stdio: "inherit" });
  execSync(
    "cargo clippy --workspace --exclude explorer-desktop --all-targets -- -D warnings",
    {
    stdio: "inherit",
  });
  execSync("node scripts/check-perf-budget.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-split-layout.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-i18n.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-split-manifest.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-split-filter-repo-plan.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-split-push-remote-plan.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-split-dry-run-workflow.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-split-push-gate.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-cef-production.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz6-dmabuf-s3.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz7-cef-wgpu-presign.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz8-accel-vulkan-sigv4.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz9-drm-vulkan-iam.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz10-ioctl-wgpu-sts.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz11-exporter-external-sts.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz12-kms-wgpu-sts-live.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz13-dumb-wgpu-sts-sigv4.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz14-dumb-prime-wgpu-sts-refresh.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz15-cef-vulkan-presign-403.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz16-cef-vk-backoff.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz17-cef-vulkan-exp-backoff.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz18-cef-scm-vk2-jitter.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz19-scm-vk-jitter-cap.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz20-cef-live-wgpu-sts.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz21-e2e-unified-refresh.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz22-tauri-profile-metrics.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz23-tauri-profile-http.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz24-swapchain-ci-prometheus.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz25-surface-grafana-smoke.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz26-live-surface-grafana-check.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz27-window-present-deploy.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz28-hw-present-alerts-deploy.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz29-vulkan-grafana-env-matrix.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz30-vk-present-khr-grafana-protect.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz31-loader-grafana-ci-reviewers.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz32-dlsym-grafana-schedule-branch.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz33-dispatch-grafana-org-branch-api.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz34-hw-queue-grafana-gate-pat-audit.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz35-present-sync-grafana-audit-gh-api.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz36-acquire-audit-store-drift.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz37-wsi-sigv4-drift-grafana.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz38-swapchain-presign-slack.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz39-imagecount-lifecycle-pagerduty.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-grafana-audit-lifecycle-tag.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-branch-drift-pagerduty.mjs", { stdio: "inherit" });
  execSync("node scripts/tag-grafana-audit-lifecycle.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/route-branch-drift-pagerduty.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/verify-grafana-audit-presign-get.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-branch-drift-slack-webhook.mjs", { stdio: "inherit" });
  execSync("node scripts/presign-get-grafana-audit.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/notify-branch-drift-slack.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/verify-grafana-audit-sigv4-put.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-branch-drift-grafana-alert.mjs", { stdio: "inherit" });
  execSync("node scripts/put-grafana-audit-sigv4.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/apply-branch-drift-grafana-alert.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/verify-grafana-audit-object-store.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-branch-protection-drift.mjs", { stdio: "inherit" });
  execSync("node scripts/ship-grafana-apply-audit.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/detect-branch-protection-drift.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/verify-grafana-apply-audit-export.mjs", { stdio: "inherit" });
  execSync("node scripts/export-grafana-apply-audit.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-grafana-org-apply-gate.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-github-pat-scope-audit.mjs", { stdio: "inherit" });
  execSync("node scripts/audit-github-pat-scope.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/verify-grafana-org-secrets.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-github-branch-protection-api.mjs", { stdio: "inherit" });
  execSync("node scripts/apply-github-branch-protection.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/verify-grafana-contact-sync.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-grafana-contact-schedule.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-branch-protection-environment-link.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-org-environment-reviewer-policy.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-github-environment-protection.mjs", { stdio: "inherit" });
  execSync("node scripts/apply-grafana-contact.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/render-deploy-profile-env.mjs osr-e2e", { stdio: "ignore" });
  execSync("node scripts/export-grafana-dashboard.mjs", { stdio: "ignore" });
  execSync("node scripts/verify-production-renderer-profiles.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-signed-release-docs.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-updater-config.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-tauri-bundle-config.mjs", { stdio: "inherit" });
  console.log("[lint] Rust fmt + clippy OK");
} else {
  console.log("[lint] no linters configured yet — skipping");
}
process.exit(0);
