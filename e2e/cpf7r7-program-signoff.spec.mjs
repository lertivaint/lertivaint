/**
 * CPF-7R-7 — extensions program signoff bootstrap.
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

const WAVE = "0.0.125-cpfshellchromeprogramcomplete-program-signoff";

test.beforeEach(async ({ page }) => {
  await page.addInitScript((shell) => {
    window.__TAURI__ = {
      core: {
        invoke: async (cmd) => {
          if (cmd === "shell_cpf7r_program_parity_status") {
            return {
              cpf7r7_signoff_contract: "cpf7r7-signoff-v1",
              program_parity_gate_ready: true,
              aggregates_r0_through_r3_ready: true,
              cpf7r0_catalog_ready: true,
              cpf7r1_runtime_host_ready: true,
              cpf7r2_sideload_ready: true,
              cpf7r3_golden_green_ready: true,
              cpf7_extensions_mv3_ready: true,
              c10_extensions_competitor_ready: true,
              cpf7r_program_ready: true,
              cpf7r_phase_count: 4,
              cpf7r_program_last_wave: "0.0.125-cpfshellchromeprogramcomplete-program-signoff",
            };
          }
          if (cmd === "shell_extensions_parity_status") {
            return { reference_golden_count: 5, mvp_api_count: 3 };
          }
          if (cmd === "shell_snapshot") return shell;
          return shell;
        },
      },
    };
  }, BASE_SHELL);
});

test("CPF-7R-7 program signoff markers", async ({ page }) => {
  await page.goto("/");
  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf7r7-signoff-contract",
    "cpf7r7-signoff-v1",
    { timeout: 15_000 },
  );
  await expect(page.locator("html")).toHaveAttribute("data-cpf7r-program-ready", "1");
  await expect(page.locator("html")).toHaveAttribute("data-cpf7r-phase-count", "4");
  await expect(page.locator("html")).toHaveAttribute("data-cpf7r-program-last-wave", WAVE);
  await expect(page.locator("html")).toHaveAttribute("data-cpf7-extensions-mv3-ready", "1");
  await expect(page.locator("html")).toHaveAttribute("data-c10-extensions-competitor-ready", "1");
});