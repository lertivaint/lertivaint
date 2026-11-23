/**
 * CPF-7 program R1 — dürüst uzantı Ayarlar metni (mock).
 */
import { test, expect } from "@playwright/test";

const BASE_SHELL = {
  tabs: [
    {
      id: 1,
      title: "Active",
      location: "https://active.example/",
      is_active: true,
      pinned: false,
      group_id: null,
      group_label: null,
      group_color: null,
      group_collapsed: null,
    },
  ],
  active_tab_id: 1,
  can_go_back: false,
  can_go_forward: false,
  active_location: "https://active.example/",
  bookmarks: [],
  find: { bar_open: false, match_count: 0, active_match: 0, query: "", renderer_sourced: false },
  zoom_factor: 1,
  tab_groups: { groups: [] },
  downloads: { item_count: 0, items: [] },
  settings: {},
  shell_profiles: { active_profile_id: "default", profiles: [{ id: "default", label: "Default" }] },
};

test.beforeEach(async ({ page }) => {
  await page.addInitScript(() => {
    localStorage.setItem("lertivaint-shell-developer-surface", "1");
  });
  await page.addInitScript((shell) => {
    window.__TAURI__ = {
      core: {
        invoke: async (cmd) => {
          if (cmd === "shell_extensions_parity_status") {
            return {
              extensions_cpf7_contract: "cpf7-extensions-v1",
              baseline_contract: "cpf7-extensions-baseline-v1",
              field_tier: "beta_daily",
              field_completeness_percent: 70,
              reference_golden_count: 5,
              reference_golden_target: 5,
              reference_golden_five_ready: true,
              mv3_mvp_api_floor_ready: true,
              mv3_api_subset_ready: true,
              mvp_api_count: 12,
              mvp_smoke_script_ready: true,
              runtime_host_ipc_ready: true,
              runtime_host_ready: true,
              sideload_ack_flow_ready: true,
              settings_engine_surface_ready: true,
              settings_host_surface_ready: true,
              settings_sideload_surface_ready: true,
              rules_digest_gate_ready: true,
              sideload_panel_bindings_ready: true,
              signature_valid: true,
              golden_five_manifests_ready: true,
              reference_golden_manifest_count: 5,
              production_gate_ready: false,
              strict_enabled: false,
            };
          }
          if (cmd === "shell_engine_status") {
            return {
              app_version: "0.0.94",
              content_mode: "iframe",
              cef_runtime_ready: false,
              cef_bundle_staged: false,
              sandbox_roadmap_phase: "CPF-7",
              smoke_urls: [],
            };
          }
          if (cmd === "shell_sandbox_parity_status") {
            return { platform_phase: "linux-capability-matrix", linux_seccomp_profile: "capability-only" };
          }
          if (cmd === "shell_web_compat_parity_status") {
            return { field_tier: "beta_daily", field_completeness_percent: 50 };
          }
          if (cmd === "shell_snapshot") return shell;
          return shell;
        },
      },
    };
  }, BASE_SHELL);
});

test("CPF-7 program R1 honest settings copy", async ({ page }) => {
  await page.goto("/");
  await expect(page.locator("html")).toHaveAttribute("data-cpf7-extensions-field-r1", "1", {
    timeout: 15_000,
  });
  await expect(page.locator("html")).toHaveAttribute("data-cpf7-field-tier", "beta_daily");
  await expect(page.locator("html")).toHaveAttribute("data-cpf7-field-completeness", "70");

  await page.locator("#shell-profile-badge").click();
  const engine = page.locator("#settings-engine-status");
  await expect(engine).toContainText("%70", { timeout: 10_000 });
  await expect(engine).toContainText("günlük beta");
  await expect(engine).toContainText("Uzantı saha kapsamı");
  await expect(engine).toContainText("5/5");
  await expect(engine).toContainText("extensions-technical");
});

test("CPF-7 consumer settings hide extensions technical", async ({ page }) => {
  await page.addInitScript(() => {
    localStorage.removeItem("lertivaint-shell-developer-surface");
  });
  await page.goto("/");
  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf7-extensions-consumer-surface",
    "cpf7-extensions-consumer-surface-v1",
    { timeout: 15_000 },
  );
  await page.locator("#shell-profile-badge").click();
  const engine = page.locator("#settings-engine-status");
  await expect(engine).not.toContainText("extensions-technical", { timeout: 10_000 });
  await expect(engine).not.toContainText("Uzantı saha kapsamı");
});