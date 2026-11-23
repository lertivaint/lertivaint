/**
 * CPF tüketici yüzey programı — boot + Ayarlar özeti (mock).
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

const WAVE = "0.0.128-cpfshellb2programkapanis-program-signoff";

test.beforeEach(async ({ page }) => {
  await page.addInitScript(({ shell, wave }) => {
    window.__TAURI__ = {
      core: {
        invoke: async (cmd) => {
          if (cmd === "shell_cpf_consumer_surface_parity_status") {
            return {
              cpf_consumer_surface_program_contract: "cpf-consumer-surface-program-v1",
              consumer_surface_program_ready: true,
              consumer_surface_phase_count: 9,
              consumer_shell_chrome_ready: true,
              consumer_boot_markers_ready: true,
              consumer_r1_chain_ready: true,
              consumer_surface_last_wave: wave,
            };
          }
          if (cmd === "shell_engine_status") {
            return {
              app_version: "0.0.94",
              content_mode: "iframe",
              cef_runtime_ready: false,
              cef_bundle_staged: false,
              sandbox_roadmap_phase: "CPF-12",
              smoke_urls: [],
            };
          }
          if (cmd === "shell_snapshot") return shell;
          return shell;
        },
      },
    };
  }, { shell: BASE_SHELL, wave: WAVE });
});

test("CPF consumer surface program bootstrap markers", async ({ page }) => {
  await page.goto("/");
  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf-consumer-surface-program-contract",
    "cpf-consumer-surface-program-v1",
    { timeout: 15_000 },
  );
  await expect(page.locator("html")).toHaveAttribute("data-cpf-consumer-surface-program-ready", "1");
  await expect(page.locator("html")).toHaveAttribute("data-cpf-consumer-surface-phase-count", "9");
});

test("CPF consumer surface program settings summary", async ({ page }) => {
  await page.goto("/");
  await page.locator("#shell-profile-badge").click();
  const engine = page.locator("#settings-engine-status");
  await expect(engine).toContainText("Günlük sürücü yüzeyleri", { timeout: 10_000 });
  await expect(engine).toContainText("9 faz");
  await expect(engine).not.toContainText("consumer-surface-technical");
});

test("CPF consumer surface operator technical line", async ({ page }) => {
  await page.addInitScript(() => {
    localStorage.setItem("lertivaint-shell-developer-surface", "1");
  });
  await page.goto("/");
  await page.locator("#shell-profile-badge").click();
  const engine = page.locator("#settings-engine-status");
  await expect(engine).toContainText("consumer-surface-technical", { timeout: 10_000 });
  await expect(engine).toContainText("chrome=1");
});