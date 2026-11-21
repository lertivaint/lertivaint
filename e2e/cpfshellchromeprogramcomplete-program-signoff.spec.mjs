/**
 * CPF-SHELL-CHROME-PROGRAM-COMPLETE — program-complete bootstrap.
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
          if (cmd === "shell_cpf_shell_chrome_program_complete_parity_status") {
            return {
              cpfshellchromeprogramcomplete_signoff_contract:
                "cpfshellchromeprogramcomplete-signoff-v1",
              program_parity_gate_ready: true,
              cpf_shell_program_kapanis_ready: true,
              shell_chrome_program_complete_ready: true,
              verify_shell_chrome_program_complete_ready: true,
              cpf_shell_chrome_program_complete_ready: true,
              cpf_shell_chrome_program_complete_last_wave:
                "0.0.126-cpfshellrealcompetitorprogram-program-signoff",
            };
          }
          if (cmd === "shell_cpf_shell_program_kapanis_parity_status") {
            return {
              cpfshellprogramkapanis_signoff_contract: "cpfshellprogramkapanis-signoff-v1",
              cpf_shell_program_kapanis_ready: true,
              cpf_shell_program_kapanis_last_wave:
                "0.0.126-cpfshellrealcompetitorprogram-program-signoff",
            };
          }
          if (cmd === "shell_cpf_shell_chrome_program_parity_status") {
            return {
              cpfshellchromeprogram_signoff_contract: "cpfshellchromeprogram-signoff-v1",
              cpf_shell_chrome_program_ready: true,
              shell_chrome_program_complete_ready: true,
              cpf_shell_chrome_program_last_wave:
                "0.0.126-cpfshellrealcompetitorprogram-program-signoff",
            };
          }
          if (cmd === "shell_snapshot") return shell;
          return shell;
        },
      },
    };
  }, BASE_SHELL);
});

test("CPF-SHELL-CHROME-PROGRAM-COMPLETE markers", async ({ page }) => {
  await page.goto("/");
  await expect(page.locator("html")).toHaveAttribute(
    "data-cpfshellchromeprogramcomplete-signoff-contract",
    "cpfshellchromeprogramcomplete-signoff-v1",
    { timeout: 15_000 },
  );
  await expect(page.locator("html")).toHaveAttribute("data-cpf-shell-chrome-program-complete-ready", "1");
  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf-shell-chrome-program-complete-last-wave",
    WAVE,
  );
  await expect(page.locator("html")).toHaveAttribute("data-verify-shell-chrome-program-complete-ready", "1");
});