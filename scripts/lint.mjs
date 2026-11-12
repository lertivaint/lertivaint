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
  const epicVerifiers = [
    "verify-e1-core-hardening",
    "verify-e2-shell",
    "verify-e3-engine",
    "verify-e4-sandbox",
    "verify-e5-osr-production",
    "verify-e6-lertiva-integration",
    "verify-e7-distribution",
    "verify-e8-sdl",
    "verify-e9-web-compat",
    "verify-e10-extensions",
    "verify-e11-devtools",
    "verify-e12-mobile",
    "verify-e13-sync-pwa",
  ];
  for (const name of epicVerifiers) {
    const scriptPath = `scripts/${name}.mjs`;
    if (existsSync(scriptPath)) {
      execSync(`node ${scriptPath}`, { stdio: "inherit" });
    }
  }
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
  execSync("node scripts/verify-faz40-recreate-version-opsgenie.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz41-region-glacier-statuspage.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz42-timing-legalhold-incidentio.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz43-fifo-mfa-zenduty.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz44-idle-replication-splunk.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz45-fence-inventory-datadog.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz46-semaphore-restore-newrelic.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz47-sharedimage-worm-azure.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz48-compositor-policy-dynatrace.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-grafana-audit-bucket-policy-lock.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-branch-drift-dynatrace-events.mjs", { stdio: "inherit" });
  execSync("node scripts/apply-grafana-audit-bucket-policy-lock.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/bridge-branch-drift-dynatrace-events.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/verify-faz49-hdr-encryption-sumo.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-grafana-audit-encryption-default.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-branch-drift-sumo-logic.mjs", { stdio: "inherit" });
  execSync("node scripts/apply-grafana-audit-encryption-default.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/bridge-branch-drift-sumo-logic.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/verify-faz50-colorspace-inventory-victorops.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-grafana-audit-inventory-verify.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-branch-drift-victorops.mjs", { stdio: "inherit" });
  execSync("node scripts/run-grafana-audit-inventory-verify.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/bridge-branch-drift-victorops.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/verify-faz51-gamma-accesslog-xmatters.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-grafana-audit-access-log-ship.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-branch-drift-xmatters.mjs", { stdio: "inherit" });
  execSync("node scripts/ship-grafana-audit-access-log.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/bridge-branch-drift-xmatters.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/verify-faz52-eotf-multipart-servicenow.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-grafana-audit-multipart-upload.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-branch-drift-servicenow.mjs", { stdio: "inherit" });
  execSync("node scripts/upload-grafana-audit-multipart.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/bridge-branch-drift-servicenow.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/verify-faz53-tonemap-checksum-jira.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-grafana-audit-checksum-manifest.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-branch-drift-jira.mjs", { stdio: "inherit" });
  execSync("node scripts/manifest-grafana-audit-checksum.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/bridge-branch-drift-jira.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/verify-faz54-widegamut-auditnotify-linear.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-grafana-audit-event-notify.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-branch-drift-linear.mjs", { stdio: "inherit" });
  execSync("node scripts/notify-grafana-audit-event.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/bridge-branch-drift-linear.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/verify-faz55-chromatic-glacier-gitlab.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-grafana-audit-glacier-restore-notify.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-branch-drift-gitlab.mjs", { stdio: "inherit" });
  execSync("node scripts/notify-grafana-audit-glacier-restore.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/bridge-branch-drift-gitlab.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/verify-faz56-whitepoint-replicate-ado.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-grafana-audit-replicate-notify.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-branch-drift-azure-devops.mjs", { stdio: "inherit" });
  execSync("node scripts/notify-grafana-audit-replicate.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/bridge-branch-drift-azure-devops.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/verify-faz57-contrast-inventory-opsgenie.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-grafana-audit-inventory-delivery-notify.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-branch-drift-opsgenie-escalation.mjs", { stdio: "inherit" });
  execSync("node scripts/notify-grafana-audit-inventory-delivery.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/bridge-branch-drift-opsgenie-escalation.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/verify-faz58-pq-legalhold-newrelic.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-grafana-audit-legal-hold-release-notify.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-branch-drift-newrelic-issue.mjs", { stdio: "inherit" });
  execSync("node scripts/notify-grafana-audit-legal-hold-release.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/bridge-branch-drift-newrelic-issue.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/verify-faz59-hlg-mfa-pagerduty.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-grafana-audit-mfa-delete-complete-notify.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-branch-drift-pagerduty-schedule.mjs", { stdio: "inherit" });
  execSync("node scripts/notify-grafana-audit-mfa-delete-complete.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/bridge-branch-drift-pagerduty-schedule.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/verify-faz60-sdr-worm-statuspage.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-grafana-audit-worm-lock-complete-notify.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-branch-drift-statuspage-component.mjs", { stdio: "inherit" });
  execSync("node scripts/notify-grafana-audit-worm-lock-complete.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/bridge-branch-drift-statuspage-component.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/verify-faz61-displaylut-checksum-victorops.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-grafana-audit-checksum-manifest-notify.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-branch-drift-victorops-timeline.mjs", { stdio: "inherit" });
  execSync("node scripts/notify-grafana-audit-checksum-manifest.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/bridge-branch-drift-victorops-timeline.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/verify-faz62-metadata-presign-xmatters.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-grafana-audit-presign-expiry-notify.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-branch-drift-xmatters-note.mjs", { stdio: "inherit" });
  execSync("node scripts/notify-grafana-audit-presign-expiry.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/bridge-branch-drift-xmatters-note.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/verify-faz63-framestamp-ship-servicenow.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-grafana-audit-ship-completion-notify.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-branch-drift-servicenow-catalog.mjs", { stdio: "inherit" });
  execSync("node scripts/notify-grafana-audit-ship-completion.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/bridge-branch-drift-servicenow-catalog.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/verify-faz64-overlay-replication-splunk.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-grafana-audit-replication-lag-notify.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-branch-drift-splunk-saved-search.mjs", { stdio: "inherit" });
  execSync("node scripts/notify-grafana-audit-replication-lag.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/bridge-branch-drift-splunk-saved-search.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/verify-faz65-damage-inventory-datadog.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-grafana-audit-inventory-stale-notify.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-branch-drift-datadog-monitor-mute.mjs", { stdio: "inherit" });
  execSync("node scripts/notify-grafana-audit-inventory-stale.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/bridge-branch-drift-datadog-monitor-mute.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/verify-faz66-hdr-legalhold-newrelic.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-grafana-audit-legal-hold-pending-notify.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-grafana-audit-legal-hold-pending-stale-notify.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-branch-drift-newrelic-deployment-marker.mjs", { stdio: "inherit" });
  execSync("node scripts/notify-grafana-audit-legal-hold-pending.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/notify-grafana-audit-legal-hold-pending-stale.mjs --dry-run", {
    stdio: "inherit",
  });
  execSync("node scripts/bridge-branch-drift-newrelic-deployment-marker.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/verify-faz67-waitidle-restore-incidentio.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-grafana-audit-restore-point-expiry-notify.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-branch-drift-incidentio-timeline-note.mjs", { stdio: "inherit" });
  execSync("node scripts/notify-grafana-audit-restore-point-expiry.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/bridge-branch-drift-incidentio-timeline-note.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/verify-faz68-fence-glacier-zenduty.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-grafana-audit-glacier-archive-notify.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-branch-drift-zenduty-oncall-override.mjs", { stdio: "inherit" });
  execSync("node scripts/notify-grafana-audit-glacier-archive.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/bridge-branch-drift-zenduty-oncall-override.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/verify-faz69-semaphore-worm-linear.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-grafana-audit-worm-lock-pending-notify.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-branch-drift-linear-label-sync.mjs", { stdio: "inherit" });
  execSync("node scripts/notify-grafana-audit-worm-lock-pending.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/bridge-branch-drift-linear-label-sync.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/verify-faz70-sharedimage-mfa-jira.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-grafana-audit-mfa-delete-pending-notify.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-branch-drift-jira-component-sync.mjs", { stdio: "inherit" });
  execSync("node scripts/notify-grafana-audit-mfa-delete-pending.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/bridge-branch-drift-jira-component-sync.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/verify-faz71-compositor-checksum-gitlab.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-grafana-audit-checksum-manifest-stale-notify.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-branch-drift-gitlab-mr-label-sync.mjs", { stdio: "inherit" });
  execSync("node scripts/notify-grafana-audit-checksum-manifest-stale.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/bridge-branch-drift-gitlab-mr-label-sync.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/verify-faz72-framelatch-presign-azure.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-grafana-audit-presign-expiry-stale-notify.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-branch-drift-azure-devops-work-item-label-sync.mjs", { stdio: "inherit" });
  execSync("node scripts/notify-grafana-audit-presign-expiry-stale.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/bridge-branch-drift-azure-devops-work-item-label-sync.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/verify-faz73-display-ship-dynatrace.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-grafana-audit-ship-completion-stale-notify.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-branch-drift-dynatrace-event-tag-sync.mjs", { stdio: "inherit" });
  execSync("node scripts/notify-grafana-audit-ship-completion-stale.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/bridge-branch-drift-dynatrace-event-tag-sync.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/verify-faz74-vsync-replication-splunk.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-grafana-audit-replication-lag-stale-notify.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-branch-drift-splunk-saved-search-tag-sync.mjs", { stdio: "inherit" });
  execSync("node scripts/notify-grafana-audit-replication-lag-stale.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/bridge-branch-drift-splunk-saved-search-tag-sync.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/verify-faz75-swapchain-inventory-datadog.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-grafana-audit-inventory-delivery-stale-notify.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-branch-drift-datadog-monitor-tag-sync.mjs", { stdio: "inherit" });
  execSync("node scripts/notify-grafana-audit-inventory-delivery-stale.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/bridge-branch-drift-datadog-monitor-tag-sync.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/verify-faz76-queue-drain-sumo.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-grafana-audit-access-log-gap-stale-notify.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-branch-drift-sumo-logic-event-tag-sync.mjs", { stdio: "inherit" });
  execSync("node scripts/notify-grafana-audit-access-log-gap-stale.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/bridge-branch-drift-sumo-logic-event-tag-sync.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/verify-faz77-flush-victorops.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-grafana-audit-access-log-ship-stale-notify.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-branch-drift-victorops-timeline-tag-sync.mjs", { stdio: "inherit" });
  execSync("node scripts/notify-grafana-audit-access-log-ship-stale.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/bridge-branch-drift-victorops-timeline-tag-sync.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/verify-faz78-idle-xmatters.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-grafana-audit-event-notify-stale-notify.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-branch-drift-xmatters-note-tag-sync.mjs", { stdio: "inherit" });
  execSync("node scripts/notify-grafana-audit-event-notify-stale.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/bridge-branch-drift-xmatters-note-tag-sync.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/verify-faz79-completion-servicenow.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-grafana-audit-replicate-notify-stale-notify.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-branch-drift-servicenow-catalog-tag-sync.mjs", { stdio: "inherit" });
  execSync("node scripts/notify-grafana-audit-replicate-notify-stale.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/bridge-branch-drift-servicenow-catalog-tag-sync.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/verify-faz80-teardown-opsgenie.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-grafana-audit-multipart-upload-stale-notify.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-branch-drift-opsgenie-escalation-tag-sync.mjs", { stdio: "inherit" });
  execSync("node scripts/notify-grafana-audit-multipart-upload-stale.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/bridge-branch-drift-opsgenie-escalation-tag-sync.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/verify-faz81-reset-pagerduty.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz82-reinit-victorops.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz83-warm-azuredevops.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz84-device-dynatrace.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz85-submit-splunk.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz86-resubmit-datadog.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz87-vsync-sumo.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz88-swapchain-tick-xmatters.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz89-frame-pacing-servicenow.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz90-display-phase-opsgenie.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz91-refresh-cadence-pagerduty.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz92-compositor-yield-victorops.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz93-submit-throttle-jira.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz94-retire-defer-gitlab.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz95-swapchain-recycle-azure.mjs", { stdio: "inherit" });
  execSync("node scripts/bridge-branch-drift-azure-devops-work-item-label-tag-sync.mjs --dry-run", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz96-present-idle-dynatrace.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-grafana-audit-glacier-archive-stale-notify.mjs", { stdio: "inherit" });
  execSync("node scripts/notify-grafana-audit-glacier-archive-stale.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/verify-faz97-flush-stretch-splunk.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-grafana-audit-glacier-restore-stale-notify.mjs", { stdio: "inherit" });
  execSync("node scripts/notify-grafana-audit-glacier-restore-stale.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/bridge-branch-drift-splunk-index-tag-sync.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/verify-faz98-drain-stretch-newrelic.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-grafana-audit-restore-point-expiry-stale-notify.mjs", { stdio: "inherit" });
  execSync("node scripts/notify-grafana-audit-restore-point-expiry-stale.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/bridge-branch-drift-newrelic-event-tag-sync.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/verify-faz99-warmup-stretch-opsgenie.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-grafana-audit-presign-get-stale-notify.mjs", { stdio: "inherit" });
  execSync("node scripts/notify-grafana-audit-presign-get-stale.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/bridge-branch-drift-opsgenie-escalation-tag-sync.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/verify-faz100-barrier-stretch-pagerduty.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-branch-drift-pagerduty-schedule-tag-sync.mjs", { stdio: "inherit" });
  execSync("node scripts/bridge-branch-drift-pagerduty-schedule-tag-sync.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/verify-faz101-completion-stretch-victorops.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz102-signal-stretch-jira.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-branch-drift-jira-component-tag-sync.mjs", { stdio: "inherit" });
  execSync("node scripts/bridge-branch-drift-jira-component-tag-sync.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/verify-faz103-teardown-stretch-gitlab.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-branch-drift-gitlab-mr-label-tag-sync.mjs", { stdio: "inherit" });
  execSync("node scripts/bridge-branch-drift-gitlab-mr-label-tag-sync.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/verify-faz104-reset-stretch-opsgenie.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz105-reinit-stretch-datadog.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz106-device-relink-splunk.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz107-warm-resume-sumo.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz108-submit-relink-xmatters.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz109-present-resubmit-servicenow.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz110-compositor-yield-pagerduty.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz111-refresh-cadence-opsgenie.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz112-submit-throttle-datadog.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz113-display-phase-splunk.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz114-frame-pacing-sumo.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz115-swapchain-tick-azure.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz116-vsync-rearm-gitlab.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz117-present-resubmit-gate-dynatrace.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz118-compositor-yield-victorops.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz119-refresh-cadence-opsgenie.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz120-submit-throttle-datadog.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz121-display-phase-splunk.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz122-frame-pacing-sumo.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz123-swapchain-tick-azure.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz124-vsync-rearm-gitlab.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz125-present-resubmit-gate-dynatrace.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz126-compositor-yield-victorops.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz127-refresh-cadence-opsgenie.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz128-submit-throttle-datadog.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz129-display-phase-splunk.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz130-frame-pacing-sumo.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz131-swapchain-tick-azure.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-faz132-vsync-rearm-gitlab.mjs", { stdio: "inherit" });
  execSync(
    "node scripts/verify-faz133-present-resubmit-gate-dynatrace.mjs",
    { stdio: "inherit" }
  );
  execSync("node scripts/verify-faz134-compositor-yield-victorops.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz135-refresh-cadence-opsgenie.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz136-submit-throttle-datadog.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz137-display-phase-splunk.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz138-frame-pacing-sumo.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz139-swapchain-tick-azure.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz140-vsync-rearm-gitlab.mjs", {
    stdio: "inherit",
  });
  execSync(
    "node scripts/verify-faz141-present-resubmit-gate-dynatrace.mjs",
    { stdio: "inherit" }
  );
  execSync("node scripts/verify-faz142-compositor-yield-victorops.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz143-refresh-cadence-opsgenie.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz144-submit-throttle-datadog.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz145-display-phase-splunk.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz146-frame-pacing-sumo.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz147-swapchain-tick-azure.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz148-vsync-rearm-gitlab.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz149-present-resubmit-gate-dynatrace.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz150-compositor-yield-victorops.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz151-refresh-cadence-opsgenie.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz152-submit-throttle-datadog.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz153-display-phase-splunk.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz154-frame-pacing-sumo.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz155-swapchain-tick-azure.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz156-vsync-rearm-gitlab.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz157-present-resubmit-gate-dynatrace.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz158-compositor-yield-victorops.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz159-refresh-cadence-opsgenie.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz160-submit-throttle-datadog.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz161-display-phase-splunk.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz162-frame-pacing-sumo.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz163-swapchain-tick-azure.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz164-vsync-rearm-gitlab.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz165-present-resubmit-gate-dynatrace.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz166-compositor-yield-victorops.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz167-refresh-cadence-opsgenie.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz168-submit-throttle-datadog.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz169-display-phase-splunk.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz170-frame-pacing-sumo.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz171-swapchain-tick-azure.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz172-vsync-rearm-gitlab.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz173-present-resubmit-gate-dynatrace.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz174-compositor-yield-victorops.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz175-refresh-cadence-opsgenie.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz176-submit-throttle-datadog.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz177-display-phase-splunk.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz178-frame-pacing-sumo.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz179-swapchain-tick-azure.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz180-vsync-rearm-gitlab.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz181-present-resubmit-gate-dynatrace.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz182-compositor-yield-victorops.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz183-refresh-cadence-opsgenie.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz184-submit-throttle-datadog.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz185-display-phase-splunk.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz186-frame-pacing-sumo.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz187-swapchain-tick-azure.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz188-vsync-rearm-gitlab.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz189-present-resubmit-gate-dynatrace.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz190-compositor-yield-victorops.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz191-refresh-cadence-opsgenie.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz192-submit-throttle-datadog.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz193-display-phase-splunk.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz194-frame-pacing-sumo.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz195-swapchain-tick-azure.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz196-vsync-rearm-gitlab.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz197-present-resubmit-gate-dynatrace.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz198-compositor-yield-victorops.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz199-refresh-cadence-opsgenie.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz200-submit-throttle-datadog.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz201-display-phase-splunk.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz202-frame-pacing-sumo.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz203-swapchain-tick-azure.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz204-vsync-rearm-gitlab.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz205-present-resubmit-gate-dynatrace.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz206-compositor-yield-victorops.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz207-refresh-cadence-opsgenie.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz208-submit-throttle-datadog.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz209-display-phase-splunk.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz210-frame-pacing-sumo.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz211-swapchain-tick-azure.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz212-vsync-rearm-gitlab.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz213-present-resubmit-gate-dynatrace.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz214-compositor-yield-victorops.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz215-refresh-cadence-opsgenie.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz216-submit-throttle-datadog.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz217-display-phase-splunk.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz218-frame-pacing-sumo.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz219-swapchain-tick-azure.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz220-vsync-rearm-gitlab.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz221-present-resubmit-gate-dynatrace.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz222-compositor-yield-victorops.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz223-refresh-cadence-opsgenie.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz224-submit-throttle-datadog.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz225-display-phase-splunk.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz226-frame-pacing-sumo.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz227-swapchain-tick-azure.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz228-vsync-rearm-gitlab.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz229-present-resubmit-gate-dynatrace.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz230-compositor-yield-victorops.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz231-refresh-cadence-opsgenie.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz232-submit-throttle-datadog.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz233-display-phase-splunk.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz234-frame-pacing-sumo.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz235-swapchain-tick-azure.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz236-vsync-rearm-gitlab.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz237-present-resubmit-gate-dynatrace.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz238-compositor-yield-victorops.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz239-refresh-cadence-opsgenie.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz240-submit-throttle-datadog.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz241-display-phase-splunk.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz242-frame-pacing-sumo.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz243-swapchain-tick-azure.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz244-vsync-rearm-gitlab.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz245-present-resubmit-gate-dynatrace.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz246-compositor-yield-victorops.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz247-refresh-cadence-opsgenie.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz248-submit-throttle-datadog.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz249-display-phase-splunk.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz250-frame-pacing-sumo.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz251-swapchain-tick-azure.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz252-vsync-rearm-gitlab.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz253-present-resubmit-gate-dynatrace.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz254-compositor-yield-victorops.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz255-refresh-cadence-opsgenie.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz256-submit-throttle-datadog.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz257-display-phase-splunk.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz258-frame-pacing-sumo.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz259-swapchain-tick-azure.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz260-vsync-rearm-gitlab.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz261-present-resubmit-gate-dynatrace.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz262-compositor-yield-victorops.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz263-refresh-cadence-opsgenie.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz264-submit-throttle-datadog.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz265-display-phase-splunk.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz266-frame-pacing-sumo.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz267-swapchain-tick-azure.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz268-vsync-rearm-gitlab.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz269-present-resubmit-gate-dynatrace.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz270-compositor-yield-victorops.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz271-refresh-cadence-opsgenie.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz272-submit-throttle-datadog.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz273-display-phase-splunk.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz274-frame-pacing-sumo.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz275-swapchain-tick-azure.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz276-vsync-rearm-gitlab.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz277-present-resubmit-gate-dynatrace.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz278-compositor-yield-victorops.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz279-refresh-cadence-opsgenie.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz280-submit-throttle-datadog.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz281-display-phase-splunk.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz282-frame-pacing-sumo.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz283-swapchain-tick-azure.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz284-vsync-rearm-gitlab.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz285-present-resubmit-gate-dynatrace.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz286-compositor-yield-victorops.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz287-refresh-cadence-opsgenie.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz288-submit-throttle-datadog.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz289-display-phase-splunk.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz290-frame-pacing-sumo.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz291-swapchain-tick-azure.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz292-vsync-rearm-gitlab.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz293-present-resubmit-gate-dynatrace.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz294-compositor-yield-victorops.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz295-refresh-cadence-opsgenie.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz296-submit-throttle-datadog.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz297-display-phase-splunk.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz298-frame-pacing-sumo.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz299-swapchain-tick-azure.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz300-vsync-rearm-gitlab.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz301-present-resubmit-gate-dynatrace.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz302-compositor-yield-victorops.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz303-refresh-cadence-opsgenie.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz304-submit-throttle-datadog.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz305-display-phase-splunk.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz306-frame-pacing-sumo.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz307-swapchain-tick-azure.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz308-vsync-rearm-gitlab.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz309-present-resubmit-gate-dynatrace.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz310-compositor-yield-victorops.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz311-refresh-cadence-opsgenie.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz312-submit-throttle-datadog.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz313-display-phase-splunk.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz314-frame-pacing-sumo.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz315-swapchain-tick-azure.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz316-vsync-rearm-gitlab.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz317-present-resubmit-gate-dynatrace.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz318-compositor-yield-victorops.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz319-refresh-cadence-opsgenie.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz320-submit-throttle-datadog.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz321-display-phase-splunk.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz322-frame-pacing-sumo.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz323-swapchain-tick-azure.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz324-vsync-rearm-gitlab.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz325-present-resubmit-gate-dynatrace.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz326-compositor-yield-victorops.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz327-refresh-cadence-opsgenie.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz328-submit-throttle-datadog.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz329-display-phase-splunk.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz330-frame-pacing-sumo.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz331-swapchain-tick-azure.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz332-vsync-rearm-gitlab.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz333-present-resubmit-gate-dynatrace.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz334-compositor-yield-victorops.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz335-refresh-cadence-opsgenie.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz336-submit-throttle-datadog.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz337-display-phase-splunk.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz338-frame-pacing-sumo.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz339-swapchain-tick-azure.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz340-vsync-rearm-gitlab.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz341-present-resubmit-gate-dynatrace.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz342-compositor-yield-victorops.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz343-refresh-cadence-opsgenie.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz344-submit-throttle-datadog.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz345-display-phase-splunk.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz346-frame-pacing-sumo.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz347-swapchain-tick-azure.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz348-vsync-rearm-gitlab.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz349-present-resubmit-gate-dynatrace.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz350-compositor-yield-victorops.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz351-refresh-cadence-opsgenie.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz352-submit-throttle-datadog.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz353-display-phase-splunk.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz354-frame-pacing-sumo.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz355-swapchain-tick-azure.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz356-vsync-rearm-gitlab.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz357-present-resubmit-gate-dynatrace.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz358-compositor-yield-victorops.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz359-refresh-cadence-opsgenie.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz360-submit-throttle-datadog.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz361-display-phase-splunk.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz362-frame-pacing-sumo.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz363-swapchain-tick-azure.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz364-vsync-rearm-gitlab.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz365-present-resubmit-gate-dynatrace.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz366-compositor-yield-victorops.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz367-refresh-cadence-opsgenie.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz368-submit-throttle-datadog.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz369-display-phase-splunk.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz370-frame-pacing-sumo.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz371-swapchain-tick-azure.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz372-vsync-rearm-gitlab.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz373-present-resubmit-gate-dynatrace.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz374-compositor-yield-victorops.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz375-refresh-cadence-opsgenie.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz376-submit-throttle-datadog.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz377-display-phase-splunk.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz378-frame-pacing-sumo.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz379-swapchain-tick-azure.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz380-vsync-rearm-gitlab.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz381-present-resubmit-gate-dynatrace.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz382-compositor-yield-victorops.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz383-refresh-cadence-opsgenie.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz384-submit-throttle-datadog.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz385-display-phase-splunk.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz386-frame-pacing-sumo.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz387-swapchain-tick-azure.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz388-vsync-rearm-gitlab.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz389-present-resubmit-gate-dynatrace.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz390-compositor-yield-victorops.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz391-refresh-cadence-opsgenie.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz392-submit-throttle-datadog.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz393-display-phase-splunk.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz394-frame-pacing-sumo.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz395-swapchain-tick-azure.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz396-vsync-rearm-gitlab.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz397-present-resubmit-gate-dynatrace.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz398-compositor-yield-victorops.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz399-refresh-cadence-opsgenie.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz400-submit-throttle-datadog.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz401-display-phase-splunk.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz402-frame-pacing-sumo.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz403-swapchain-tick-azure.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz404-vsync-rearm-gitlab.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz405-present-resubmit-gate-dynatrace.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz406-compositor-yield-victorops.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz407-refresh-cadence-opsgenie.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz408-submit-throttle-datadog.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz409-display-phase-splunk.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz410-frame-pacing-sumo.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz411-swapchain-tick-azure.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz412-vsync-rearm-gitlab.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz413-present-resubmit-gate-dynatrace.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz414-compositor-yield-victorops.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz415-submit-throttle-pagerduty.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz416-refresh-cadence-opsgenie.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz417-display-phase-datadog.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz418-frame-pacing-sumo.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz419-swapchain-tick-azure.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz420-vsync-rearm-gitlab.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz421-present-resubmit-dynatrace.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz422-compositor-yield-victorops.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz423-submit-throttle-pagerduty.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz424-refresh-cadence-opsgenie.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz425-display-phase-datadog.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz426-frame-pacing-sumo.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz427-swapchain-tick-azure.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz428-vsync-rearm-gitlab.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz429-present-resubmit-dynatrace.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz430-compositor-yield-victorops.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz431-submit-throttle-pagerduty.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz432-refresh-cadence-opsgenie.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz433-display-phase-datadog.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz434-frame-pacing-sumo.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz435-swapchain-tick-azure.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz436-vsync-rearm-gitlab.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz437-present-resubmit-dynatrace.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz438-compositor-yield-victorops.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz439-submit-throttle-pagerduty.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz440-refresh-cadence-opsgenie.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz441-display-phase-datadog.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz442-frame-pacing-sumo.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz443-swapchain-tick-azure.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz444-vsync-rearm-gitlab.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz445-present-resubmit-dynatrace.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz446-compositor-yield-victorops.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz447-submit-throttle-pagerduty.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz448-refresh-cadence-opsgenie.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz449-display-phase-datadog.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz450-frame-pacing-sumo.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz451-swapchain-tick-azure.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz452-vsync-rearm-gitlab.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz453-present-resubmit-dynatrace.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz454-compositor-yield-victorops.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz455-submit-throttle-pagerduty.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz456-refresh-cadence-opsgenie.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz457-display-phase-datadog.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz458-frame-pacing-sumo.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz459-swapchain-tick-azure.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz460-vsync-rearm-gitlab.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz461-present-resubmit-dynatrace.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz462-compositor-yield-victorops.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz463-submit-throttle-pagerduty.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz464-refresh-cadence-opsgenie.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz465-display-phase-datadog.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz466-frame-pacing-sumo.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz467-swapchain-tick-azure.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz468-vsync-rearm-gitlab.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz469-present-resubmit-dynatrace.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-faz470-compositor-yield-victorops.mjs", {
    stdio: "inherit",
  });
  execSync(
    "node scripts/verify-branch-drift-dynatrace-deployment-marker-tag-sync.mjs",
    { stdio: "inherit" }
  );
  execSync(
    "node scripts/bridge-branch-drift-dynatrace-deployment-marker-tag-sync.mjs --dry-run",
    { stdio: "inherit" }
  );
  execSync("node scripts/verify-grafana-audit-worm-lock.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-branch-drift-azure-monitor.mjs", { stdio: "inherit" });
  execSync("node scripts/apply-grafana-audit-worm-lock.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/bridge-branch-drift-azure-monitor.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/verify-grafana-audit-restore-point.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-branch-drift-newrelic-events.mjs", { stdio: "inherit" });
  execSync("node scripts/apply-grafana-audit-restore-point.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/bridge-branch-drift-newrelic-events.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/verify-grafana-audit-inventory-manifest.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-branch-drift-datadog-events.mjs", { stdio: "inherit" });
  execSync("node scripts/manifest-grafana-audit-inventory.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/bridge-branch-drift-datadog-events.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/verify-grafana-audit-replication-lock.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-branch-drift-splunk-hec.mjs", { stdio: "inherit" });
  execSync("node scripts/apply-grafana-audit-replication-lock.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/bridge-branch-drift-splunk-hec.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/verify-grafana-audit-mfa-delete-lock.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-branch-drift-zenduty.mjs", { stdio: "inherit" });
  execSync("node scripts/apply-grafana-audit-mfa-delete-lock.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/bridge-branch-drift-zenduty.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/verify-grafana-audit-legal-hold.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-branch-drift-incidentio.mjs", { stdio: "inherit" });
  execSync("node scripts/apply-grafana-audit-legal-hold.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/bridge-branch-drift-incidentio.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/verify-grafana-audit-glacier.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-branch-drift-statuspage.mjs", { stdio: "inherit" });
  execSync("node scripts/transition-grafana-audit-glacier.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/update-branch-drift-statuspage.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/verify-grafana-audit-object-version.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-branch-drift-opsgenie.mjs", { stdio: "inherit" });
  execSync("node scripts/version-grafana-audit-object.mjs --dry-run", { stdio: "inherit" });
  execSync("node scripts/bridge-branch-drift-opsgenie.mjs --dry-run", { stdio: "inherit" });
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
  execSync("node scripts/verify-e7-distribution.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-tauri-bundle-config.mjs", { stdio: "inherit" });
  console.log("[lint] Rust fmt + clippy OK");
} else {
  console.log("[lint] no linters configured yet — skipping");
}
process.exit(0);
