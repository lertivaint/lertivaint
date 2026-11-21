/**
 * CPF-6R-0 — web compat catalog bootstrap + settings row.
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
          if (cmd === "shell_web_compat_parity_status") {
            return {
              web_compat_cpf6_contract: "cpf6-web-compat-v1",
              cpf6r0_catalog_contract: "cpf6r0-catalog-v1",
              fixture_catalog_ready: true,
              c9_fixture_floor_ready: true,
              golden_live_subset_ready: true,
              golden_live_url_count: 10,
              fixture_count: 100,
              fixture_category_count: 12,
              fixture_min_count: 50,
              c9_fixture_min: 100,
              golden_live_target: 50,
              golden_live_urls: ["https://example.com/"],
              fixtures_valid: true,
              production_gate_ready: false,
            };
          }
          if (cmd === "shell_engine_status") {
            return {
              app_version: "0.0.94",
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

test("CPF-6R-0 catalog markers", async ({ page }) => {
  await page.goto("/");
  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf6r0-catalog-contract",
    "cpf6r0-catalog-v1",
    { timeout: 15_000 },
  );
  await expect(page.locator("html")).toHaveAttribute("data-cpf6-fixture-catalog-ready", "1");
  await expect(page.locator("html")).toHaveAttribute("data-cpf6-golden-live-url-count", "10");

  await page.locator("#shell-profile-badge").click();
  await expect(page.locator("#settings-engine-status")).toContainText("CPF-6 fixtures=100", {
    timeout: 10_000,
  });
  await expect(page.locator("html")).toHaveAttribute("data-cpf6r0-settings-surface", "1");
});