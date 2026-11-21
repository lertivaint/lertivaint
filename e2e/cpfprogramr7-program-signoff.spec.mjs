/**
 * CPF-PROGRAM-R-7 — master program signoff bootstrap.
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

const WAVE = "0.0.126-cpfshellrealcompetitorprogram-program-signoff";

test.beforeEach(async ({ page }) => {
  await page.addInitScript((shell) => {
    window.__TAURI__ = {
      core: {
        invoke: async (cmd) => {
          if (cmd === "shell_cpf_program_r7_parity_status") {
            return {
              cpfprogramr7_signoff_contract: "cpfprogramr7-signoff-v1",
              program_parity_gate_ready: true,
              aggregates_cpf4_through_cpf12_ready: true,
              cpf4r_program_ready: true,
              cpf5r_program_ready: true,
              cpf6r_program_ready: true,
              cpf7r_program_ready: true,
              cpf8r_program_ready: true,
              cpf9r_program_ready: true,
              cpf10r_program_ready: true,
              cpf11r_program_ready: true,
              cpf12r_program_ready: true,
              cpf_program_r7_ready: true,
              cpf_program_r7_target_count: 9,
              cpf_program_r7_last_wave: "0.0.126-cpfshellrealcompetitorprogram-program-signoff",
            };
          }
          if (cmd === "shell_snapshot") return shell;
          return shell;
        },
      },
    };
  }, BASE_SHELL);
});

test("CPF-PROGRAM-R-7 master signoff markers", async ({ page }) => {
  await page.goto("/");
  await expect(page.locator("html")).toHaveAttribute(
    "data-cpfprogramr7-signoff-contract",
    "cpfprogramr7-signoff-v1",
    { timeout: 15_000 },
  );
  await expect(page.locator("html")).toHaveAttribute("data-cpf-program-r7-ready", "1");
  await expect(page.locator("html")).toHaveAttribute("data-cpf-program-r7-target-count", "9");
  await expect(page.locator("html")).toHaveAttribute("data-cpf-program-r7-last-wave", WAVE);
  await expect(page.locator("html")).toHaveAttribute("data-cpf-program-r7-aggregates-ready", "1");
});