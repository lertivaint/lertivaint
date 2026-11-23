/**
 * CPF-10 program R1 — dürüst dağıtım Ayarlar metni (mock).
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
  await page.addInitScript(() => {
    localStorage.setItem("lertivaint-shell-developer-surface", "1");
  });
  await page.addInitScript((shell) => {
    window.__TAURI__ = {
      core: {
        invoke: async (cmd) => {
          if (cmd === "shell_distribution_parity_status") {
            return {
              distribution_cpf10_contract: "cpf10-distribution-v1",
              app_version: "0.0.94",
              release_channel: "stable",
              channel_stable_compatible: true,
              prod_origin: "https://lertivault.xyz",
              updater_manifest_path: "/releases/updater.json",
              updater_pubkey_synced: true,
              release_matrix_documented: true,
              vitrin_origin_ready: true,
              updater_runtime_configured: false,
              distribution_contract_ready: true,
              production_gate_ready: false,
            };
          }
          if (cmd === "shell_engine_status") {
            return {
              app_version: "0.0.94",
              content_mode: "iframe",
              cef_runtime_ready: false,
              cef_bundle_staged: false,
              sandbox_roadmap_phase: "CPF-10",
              smoke_urls: [],
            };
          }
          if (cmd === "shell_snapshot") return shell;
          return shell;
        },
      },
    };
  }, BASE_SHELL);
});

test("CPF-10 program R1 honest settings copy", async ({ page }) => {
  await page.goto("/");
  await expect(page.locator("html")).toHaveAttribute("data-cpf10-distribution-field-r1", "1", {
    timeout: 15_000,
  });
  await expect(page.locator("html")).toHaveAttribute("data-cpf10-field-tier", "beta_daily");

  await page.locator("#shell-profile-badge").click();
  const engine = page.locator("#settings-engine-status");
  await expect(engine).toContainText("günlük beta", { timeout: 10_000 });
  await expect(engine).toContainText("Dağıtım saha kapsamı");
  await expect(engine).toContainText("lertivault.xyz");
  await expect(engine).toContainText("distribution-technical");
  await expect(engine).toContainText("updater=0");
});

test("CPF-10 consumer settings hide distribution technical", async ({ page }) => {
  await page.addInitScript(() => {
    localStorage.removeItem("lertivaint-shell-developer-surface");
  });
  await page.goto("/");
  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf10-distribution-consumer-surface",
    "cpf10-distribution-consumer-surface-v1",
    { timeout: 15_000 },
  );
  await page.locator("#shell-profile-badge").click();
  const engine = page.locator("#settings-engine-status");
  await expect(engine).not.toContainText("distribution-technical", { timeout: 10_000 });
  await expect(engine).not.toContainText("Dağıtım saha kapsamı");
});