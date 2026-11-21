/**
 * CPF-5R-7 — sandbox program signoff bootstrap.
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
          if (cmd === "shell_cpf5r_program_parity_status") {
            return {
              cpf5r7_signoff_contract: "cpf5r7-signoff-v1",
              program_parity_gate_ready: true,
              aggregates_r0_through_r4_ready: true,
              cpf5r0_platform_ready: true,
              cpf5r1_macos_ready: true,
              cpf5r2_windows_ready: true,
              cpf5r3_security_ready: true,
              cpf5r4_sdl_ready: true,
              cpf5_sandbox_security_ready: true,
              c4_sandbox_competitor_ready: true,
              cpf5r_program_ready: true,
              cpf5r_phase_count: 5,
              cpf5r_program_last_wave: "0.0.126-cpfshellrealcompetitorprogram-program-signoff",
            };
          }
          if (cmd === "shell_sandbox_parity_status") {
            return {
              platform_phase: "linux-capability-matrix",
              cpf5r4_sdl_contract: "cpf5r4-sdl-v1",
            };
          }
          if (cmd === "shell_snapshot") return shell;
          return shell;
        },
      },
    };
  }, BASE_SHELL);
});

test("CPF-5R-7 program signoff markers", async ({ page }) => {
  await page.goto("/");
  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf5r7-signoff-contract",
    "cpf5r7-signoff-v1",
    { timeout: 15_000 },
  );
  await expect(page.locator("html")).toHaveAttribute("data-cpf5r-program-ready", "1");
  await expect(page.locator("html")).toHaveAttribute("data-cpf5r-phase-count", "5");
  await expect(page.locator("html")).toHaveAttribute("data-cpf5r-program-last-wave", WAVE);
  await expect(page.locator("html")).toHaveAttribute("data-cpf5-sandbox-security-ready", "1");
  await expect(page.locator("html")).toHaveAttribute("data-c4-sandbox-competitor-ready", "1");
});