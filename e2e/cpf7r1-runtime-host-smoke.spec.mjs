/**
 * CPF-7R-1 — runtime host smoke bootstrap + settings row.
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
          if (cmd === "shell_extensions_parity_status") {
            return {
              extensions_cpf7_contract: "cpf7-extensions-v1",
              cpf7r0_catalog_contract: "cpf7r0-catalog-v1",
              cpf7r1_runtime_host_contract: "cpf7r1-runtime-host-v1",
              mvp_api_count: 3,
              reference_golden_count: 5,
              reference_golden_target: 5,
              reference_golden_five_ready: true,
              mv3_mvp_api_floor_ready: true,
              settings_engine_surface_ready: true,
              mvp_smoke_script_ready: true,
              runtime_host_ipc_ready: true,
              settings_host_surface_ready: true,
              sideload_ack_flow_ready: true,
              mv3_api_subset_ready: true,
              runtime_host_ready: false,
            };
          }
          if (cmd === "shell_engine_status") {
            return {
              app_version: "0.0.101",
              content_mode: "iframe",
              cef_runtime_ready: false,
              cef_bundle_staged: false,
              sandbox_roadmap_phase: "CPF-5",
              smoke_urls: [],
            };
          }
          if (cmd === "shell_sandbox_parity_status") {
            return { platform_phase: "linux-capability-matrix", linux_seccomp_profile: "capability-only" };
          }
          if (cmd === "shell_snapshot") return shell;
          return shell;
        },
      },
    };
  }, BASE_SHELL);
});

test("CPF-7R-1 runtime host markers", async ({ page }) => {
  await page.goto("/");
  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf7r1-runtime-host-contract",
    "cpf7r1-runtime-host-v1",
    { timeout: 15_000 },
  );
  await expect(page.locator("html")).toHaveAttribute("data-cpf7-mvp-smoke-script-ready", "1");
  await expect(page.locator("html")).toHaveAttribute("data-cpf7-runtime-host-ipc-ready", "1");

  await page.locator("#shell-profile-badge").click();
  await expect(page.locator("#settings-engine-status")).toContainText("smoke=1", {
    timeout: 10_000,
  });
  await expect(page.locator("#settings-engine-status")).toContainText("ipc=1");
  await expect(page.locator("html")).toHaveAttribute("data-cpf7r1-settings-surface", "1");
});