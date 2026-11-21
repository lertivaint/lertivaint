/**
 * CPF-8R-7 — DevTools program signoff bootstrap.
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
          if (cmd === "shell_cpf8r_program_parity_status") {
            return {
              cpf8r7_signoff_contract: "cpf8r7-signoff-v1",
              program_parity_gate_ready: true,
              aggregates_r0_ready: true,
              cpf8r0_catalog_ready: true,
              cpf8_devtools_ready: true,
              c11_devtools_competitor_ready: true,
              cpf8r_program_ready: true,
              cpf8r_phase_count: 1,
              cpf8r_program_last_wave: "0.0.125-cpfshellchromeprogramcomplete-program-signoff",
            };
          }
          if (cmd === "shell_devtools_parity_status") {
            return {
              inspect_fixture_catalog_ready: true,
              default_port: 9222,
            };
          }
          if (cmd === "shell_snapshot") return shell;
          return shell;
        },
      },
    };
  }, BASE_SHELL);
});

test("CPF-8R-7 program signoff markers", async ({ page }) => {
  await page.goto("/");
  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf8r7-signoff-contract",
    "cpf8r7-signoff-v1",
    { timeout: 15_000 },
  );
  await expect(page.locator("html")).toHaveAttribute("data-cpf8r-program-ready", "1");
  await expect(page.locator("html")).toHaveAttribute("data-cpf8r-phase-count", "1");
  await expect(page.locator("html")).toHaveAttribute("data-cpf8r-program-last-wave", WAVE);
  await expect(page.locator("html")).toHaveAttribute("data-cpf8-devtools-ready", "1");
  await expect(page.locator("html")).toHaveAttribute("data-c11-devtools-competitor-ready", "1");
});