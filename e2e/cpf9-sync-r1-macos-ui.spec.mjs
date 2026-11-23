/**
 * CPF-9 program R1 — dürüst Sync/PWA Ayarlar metni (mock).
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
          if (cmd === "shell_sync_pwa_parity_status") {
            return {
              sync_cpf9_contract: "cpf9-sync-pwa-v1",
              field_tier: "beta_daily",
              field_completeness_percent: 70,
              reading_list_schema: "reading-list-v1",
              local_only_default: true,
              cloud_sync_enabled: false,
              export_import_ready: true,
              offline_shell_ready: true,
              auth_stub_documented: true,
              roundtrip_profile_a: "cpf9-device-a",
              roundtrip_profile_b: "cpf9-device-b",
              two_device_roundtrip_ready: true,
              local_first_default: true,
              pwa_install_eligible: true,
              production_gate_ready: false,
            };
          }
          if (cmd === "shell_engine_status") {
            return {
              app_version: "0.0.94",
              content_mode: "iframe",
              cef_runtime_ready: false,
              cef_bundle_staged: false,
              sandbox_roadmap_phase: "CPF-9",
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

test("CPF-9 program R1 honest settings copy", async ({ page }) => {
  await page.goto("/");
  await expect(page.locator("html")).toHaveAttribute("data-cpf9-sync-field-r1", "1", {
    timeout: 15_000,
  });
  await expect(page.locator("html")).toHaveAttribute("data-cpf9-field-tier", "beta_daily");
  await expect(page.locator("html")).toHaveAttribute("data-cpf9-field-completeness", "70");

  await page.locator("#shell-profile-badge").click();
  const engine = page.locator("#settings-engine-status");
  await expect(engine).toContainText("70%", { timeout: 10_000 });
  await expect(engine).toContainText("günlük beta");
  await expect(engine).toContainText("Eşitleme saha kapsamı");
  await expect(engine).toContainText("sync-technical");
  await expect(engine).toContainText("reading-list-v1");
});

test("CPF-9 consumer settings hide sync technical", async ({ page }) => {
  await page.addInitScript(() => {
    localStorage.removeItem("lertivaint-shell-developer-surface");
  });
  await page.goto("/");
  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf9-sync-consumer-surface",
    "cpf9-sync-consumer-surface-v1",
    { timeout: 15_000 },
  );
  await page.locator("#shell-profile-badge").click();
  const engine = page.locator("#settings-engine-status");
  await expect(engine).not.toContainText("sync-technical", { timeout: 10_000 });
  await expect(engine).not.toContainText("Eşitleme saha kapsamı");
});