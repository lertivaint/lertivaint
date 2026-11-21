/**
 * CPF-6R-4 — golden 50 bootstrap + settings golden/target display.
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
              cpf6r4_golden_fifty_contract: "cpf6r4-golden-fifty-v1",
              golden_fifty_catalog_ready: true,
              golden_live_url_count: 50,
              golden_live_target: 50,
              fixture_count: 100,
              fixture_category_count: 12,
              settings_breakage_report_surface_ready: true,
              settings_wpt_subset_surface_ready: true,
              wpt_subset_count: 8,
              golden_smoke_url_count: 50,
            };
          }
          if (cmd === "shell_engine_status") {
            return {
              app_version: "0.0.98",
              content_mode: "iframe",
              smoke_urls: [],
              sandbox_roadmap_phase: "CPF-5",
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

test("CPF-6R-4 golden fifty markers", async ({ page }) => {
  await page.goto("/");
  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf6r4-golden-fifty-contract",
    "cpf6r4-golden-fifty-v1",
    { timeout: 15_000 },
  );
  await expect(page.locator("html")).toHaveAttribute("data-cpf6-golden-fifty-ready", "1");
  await expect(page.locator("html")).toHaveAttribute("data-cpf6-golden-live-url-count", "50");

  await page.locator("#shell-profile-badge").click();
  await expect(page.locator("#settings-engine-status")).toContainText("golden=50/50", {
    timeout: 10_000,
  });
  await expect(page.locator("html")).toHaveAttribute("data-cpf6r4-settings-surface", "1");
});