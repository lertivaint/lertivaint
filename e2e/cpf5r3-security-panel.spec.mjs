/**
 * CPF-5R-3 — site permissions panel + bootstrap markers.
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
        invoke: async (cmd, args = {}) => {
          if (cmd === "navigate") {
            const url = args?.url ?? shell.active_location;
            return {
              location: url,
              document_title: "Permissions",
              tab_kind: "web",
              use_iframe: true,
              shell: { ...shell, active_location: url },
            };
          }
          if (cmd === "shell_sandbox_parity_status") {
            return {
              sandbox_cpf5_contract: "cpf5-sandbox-v1",
              cpf5r0_platform_contract: "cpf5r0-platform-v1",
              cpf5r1_macos_contract: "cpf5r1-macos-v1",
              cpf5r2_windows_contract: "cpf5r2-windows-v1",
              cpf5r3_security_contract: "cpf5r3-security-v1",
              platform_phase: "linux-capability-matrix",
              linux_seccomp_profile: "capability-only",
              sandbox_enforcement_enabled: false,
              platform_stub_gate_ready: true,
              linux_capability_matrix_ready: true,
              seccomp_profile_ready: true,
              capability_row_count: 6,
              cef_runtime_ready: false,
              macos_cef_helper_runtime: false,
              cef_subprocess_helper_ready: true,
              macos_seatbelt_renderer: false,
              macos_seatbelt_profile_ready: true,
              windows_stub_roadmap_ready: true,
              site_per_process_enforced: false,
              active_site_slots: 0,
              site_permission_catalog_ready: true,
              permission_kind_count: 3,
              site_permission_override_count: 0,
              settings_hub_embed_ready: true,
              tab_count: 1,
            };
          }
          if (cmd === "shell_engine_status") {
            return {
              app_version: "0.0.91",
              content_mode: "iframe",
              cef_runtime_ready: false,
              cef_bundle_staged: false,
              sandbox_roadmap_phase: "CPF-5",
              smoke_urls: [],
            };
          }
          if (cmd === "shell_site_permissions_panel") {
            return {
              active_origin: "https://active.example",
              rows: [
                { kind: "cookies", decision: "default" },
                { kind: "javascript", decision: "default" },
                { kind: "notifications", decision: "default" },
              ],
              override_count: 0,
            };
          }
          if (cmd === "shell_snapshot") return shell;
          return shell;
        },
      },
    };
  }, BASE_SHELL);
});

test("CPF-5R-3 security panel markers", async ({ page }) => {
  await page.goto("/");
  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf5r3-security-contract",
    "cpf5r3-security-v1",
    { timeout: 15_000 },
  );
  await expect(page.locator("html")).toHaveAttribute("data-cpf5-permission-catalog-ready", "1");
  await expect(page.locator("html")).toHaveAttribute("data-cpf5-permission-kind-count", "3");

  await page.locator("#chrome-overflow-toggle").click();
  await page.locator('[data-shell-action="openSitePermissionsPanel"]').click();
  await expect(page.locator("#content")).toHaveAttribute("src", /permissions\.html/, {
    timeout: 10_000,
  });
  await expect(page.locator("#site-permissions-panel")).toHaveClass(/hidden/);
});