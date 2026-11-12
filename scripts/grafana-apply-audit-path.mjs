import { existsSync } from "node:fs";

export const GRAFANA_APPLY_AUDIT_EXAMPLE = "docs/grafana/apply-audit.example.jsonl";

export function defaultGrafanaApplyAuditPath() {
  return process.env.LERTIVAINT_GRAFANA_APPLY_AUDIT_PATH ?? "dist/grafana-apply-audit.jsonl";
}

/** Prefer dist export; in dry-run CI, fall back to committed example before export runs. */
export function resolveGrafanaApplyAuditPath({ dryRun = false } = {}) {
  const configured = process.env.LERTIVAINT_GRAFANA_APPLY_AUDIT_PATH;
  if (configured && existsSync(configured)) return configured;
  const dist = defaultGrafanaApplyAuditPath();
  if (existsSync(dist)) return dist;
  if (dryRun && existsSync(GRAFANA_APPLY_AUDIT_EXAMPLE)) {
    return GRAFANA_APPLY_AUDIT_EXAMPLE;
  }
  return configured ?? dist;
}
