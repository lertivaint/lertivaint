/**
 * CPF-1R-10 — CEF motor program-complete bootstrap.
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
          if (cmd === "shell_cpf1_motor_program_parity_status") {
            return {
              cpf1_motor_program_complete_contract: "cpf1-motor-program-complete-v1",
              program_complete_ready: true,
              aggregates_r2_through_r9_ready: true,
              c3_cef_competitor_ready: true,
              golden_percent: 100,
              platform_parity_percent: 100,
              stability_percent: 100,
              cpf1_motor_program_ready: true,
              cpf1_motor_phase_count: 9,
            };
          }
          if (cmd === "shell_snapshot") return shell;
          return shell;
        },
      },
    };
  }, BASE_SHELL);
});

test("CPF-1 motor program-complete markers", async ({ page }) => {
  await page.goto("/");
  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf1-motor-program-complete-contract",
    "cpf1-motor-program-complete-v1",
    { timeout: 15_000 },
  );
  await expect(page.locator("html")).toHaveAttribute("data-cpf1-motor-program-ready", "1");
  await expect(page.locator("html")).toHaveAttribute("data-cpf1-motor-phase-count", "9");
  await expect(page.locator("html")).toHaveAttribute("data-cpf1-cef-motor-golden-percent", "100");
  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf1-cef-motor-platform-parity-percent",
    "100",
  );
  await expect(page.locator("html")).toHaveAttribute("data-cpf1-cef-motor-stability-percent", "100");
  await expect(page.locator("html")).toHaveAttribute("data-c3-cef-competitor-ready", "1");
});