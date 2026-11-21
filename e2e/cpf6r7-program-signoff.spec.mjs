/**
 * CPF-6R-7 — web compat program signoff bootstrap.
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
          if (cmd === "shell_cpf6r_program_parity_status") {
            return {
              cpf6r7_signoff_contract: "cpf6r7-signoff-v1",
              program_parity_gate_ready: true,
              aggregates_r0_through_r4_ready: true,
              cpf6r0_catalog_ready: true,
              cpf6r1_golden_smoke_ready: true,
              cpf6r2_breakage_report_ready: true,
              cpf6r3_wpt_subset_ready: true,
              cpf6r4_golden_fifty_ready: true,
              cpf6_web_compat_ready: true,
              c9_web_compat_competitor_ready: true,
              cpf6r_program_ready: true,
              cpf6r_phase_count: 5,
              cpf6r_program_last_wave: "0.0.125-cpfshellchromeprogramcomplete-program-signoff",
            };
          }
          if (cmd === "shell_web_compat_parity_status") {
            return { fixture_count: 100, golden_live_url_count: 50 };
          }
          if (cmd === "shell_snapshot") return shell;
          return shell;
        },
      },
    };
  }, BASE_SHELL);
});

test("CPF-6R-7 program signoff markers", async ({ page }) => {
  await page.goto("/");
  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf6r7-signoff-contract",
    "cpf6r7-signoff-v1",
    { timeout: 15_000 },
  );
  await expect(page.locator("html")).toHaveAttribute("data-cpf6r-program-ready", "1");
  await expect(page.locator("html")).toHaveAttribute("data-cpf6r-phase-count", "5");
  await expect(page.locator("html")).toHaveAttribute("data-cpf6r-program-last-wave", WAVE);
  await expect(page.locator("html")).toHaveAttribute("data-cpf6-web-compat-ready", "1");
  await expect(page.locator("html")).toHaveAttribute("data-c9-web-compat-competitor-ready", "1");
});