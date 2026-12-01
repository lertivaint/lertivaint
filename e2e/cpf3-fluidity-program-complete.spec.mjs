/**
 * CPF-3R-10 — fluidity program-complete bootstrap.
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
          if (cmd === "shell_cpf3_fluidity_program_parity_status") {
            return {
              cpf3_fluidity_program_complete_contract: "cpf3-fluidity-program-complete-v1",
              cpf3_fluidity_chrome_premium_contract: "cpf3-fluidity-chrome-premium-v1",
              program_complete_ready: true,
              aggregates_r0_through_r3_ready: true,
              b5_osr_competitor_ready: true,
              intel_hz_percent: 100,
              scroll_jank_percent: 100,
              arm64_present_percent: 100,
              felt_fluidity_target_percent: 98,
              cpf3_fluidity_program_ready: true,
              cpf3_fluidity_phase_count: 8,
              cpf3_fluidity_tab_sync_contract: "cpf3-fluidity-tab-sync-v1",
              tab_sync_ready: true,
            };
          }
          if (cmd === "shell_snapshot") return shell;
          return shell;
        },
      },
    };
  }, BASE_SHELL);
});

test("CPF-3 fluidity program-complete markers", async ({ page }) => {
  await page.goto("/");
  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf3-fluidity-program-complete-contract",
    "cpf3-fluidity-program-complete-v1",
    { timeout: 15_000 },
  );
  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf3-fluidity-chrome-premium-contract",
    "cpf3-fluidity-chrome-premium-v1",
  );
  await expect(page.locator("html")).toHaveAttribute("data-cpf3-fluidity-program-ready", "1");
  await expect(page.locator("html")).toHaveAttribute("data-cpf3-fluidity-phase-count", "8");
  await expect(page.locator("html")).toHaveAttribute("data-cpf3-fluidity-intel-hz-percent", "100");
  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf3-fluidity-scroll-jank-percent",
    "100",
  );
  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf3-fluidity-arm64-present-percent",
    "100",
  );
  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf3-fluidity-tab-sync-contract",
    "cpf3-fluidity-tab-sync-v1",
  );
  await expect(page.locator("html")).toHaveAttribute("data-cpf3-fluidity-tab-sync-ready", "1");
});