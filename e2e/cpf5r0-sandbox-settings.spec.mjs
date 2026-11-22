/**
 * CPF-5R-0 — sandbox parity bootstrap + ayarlar motor satırı.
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
  await page.addInitScript((shell) => {
    window.__TAURI__ = {
      core: {
        invoke: async (cmd) => {
          if (cmd === "shell_sandbox_parity_status") {
            return {
              sandbox_cpf5_contract: "cpf5-sandbox-v1",
              baseline_contract: "cpf5-sandbox-baseline-v1",
              cpf5r0_platform_contract: "cpf5r0-platform-v1",
              platform_phase: "linux-capability-matrix",
              linux_seccomp_profile: "capability-only",
              sandbox_enforcement_enabled: false,
              sandbox_enforce_effective: false,
              macos_seatbelt_effective: false,
              field_tier: "linux_capability_matrix",
              field_completeness_percent: 55,
              platform_stub_gate_ready: true,
              linux_capability_matrix_ready: true,
              seccomp_profile_ready: true,
              capability_row_count: 6,
              cef_runtime_ready: false,
              macos_cef_helper_runtime: false,
              macos_seatbelt_renderer: false,
              site_permission_override_count: 0,
              tab_count: 1,
            };
          }
          if (cmd === "shell_engine_status") {
            return {
              app_version: "0.0.88",
              content_mode: "iframe",
              cef_runtime_ready: false,
              cef_bundle_staged: false,
              sandbox_roadmap_phase: "CPF-5",
              smoke_urls: [],
            };
          }
          if (cmd === "shell_snapshot") return shell;
          return shell;
        },
      },
    };
  }, BASE_SHELL);
});

test("CPF-5R-0 sandbox markers and settings engine row", async ({ page }) => {
  await page.goto("/");
  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf5r0-platform-contract",
    "cpf5r0-platform-v1",
    { timeout: 15_000 },
  );
  await expect(page.locator("html")).toHaveAttribute("data-cpf5-linux-matrix-ready", "1");
  await expect(page.locator("html")).toHaveAttribute("data-cpf5-stub-gate-ready", "1");

  await page.locator("#shell-profile-badge").click();
  await expect(page.locator("#shell-settings-panel")).not.toHaveClass(/hidden/);
  await expect(page.locator("#settings-engine-status")).toContainText("CPF-5", {
    timeout: 10_000,
  });
  await expect(page.locator("#settings-engine-status")).toHaveAttribute(
    "data-cpf5r0-platform-contract",
    "cpf5r0-platform-v1",
  );
  await expect(page.locator("html")).toHaveAttribute("data-cpf5r0-settings-surface", "1");
});