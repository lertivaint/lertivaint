/**
 * ADR-470 F5 — arama sağlayıcı Playwright (mock Tauri).
 */
import { test, expect } from "@playwright/test";

const BASE_SHELL = {
  tabs: [
    {
      id: 1,
      title: "Home",
      location: "https://example.com/",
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
  active_location: "https://example.com/",
  bookmarks: [],
  find: { bar_open: false, match_count: 0, active_match: 0, query: "", renderer_sourced: false },
  zoom_factor: 1,
  tab_groups: { groups: [] },
  downloads: { item_count: 0, items: [] },
  settings: {
    search_engine: "bing",
    eu_search_engine_choice_completed: true,
    homepage_url: "https://example.com/",
    startup_mode: "restore_last_session",
  },
  shell_profiles: {
    active_profile_id: "default",
    profiles: [{ id: "default", label: "Default" }],
  },
};

test.beforeEach(async ({ page }) => {
  await page.addInitScript((shell) => {
    const resolveOmnibox = (raw, st, surface) => {
      const engine = st.settings?.search_engine ?? "bing";
      const trimmed = String(raw ?? "").trim();
      if (!trimmed) {
        return st.settings?.homepage_url ?? "https://example.com/";
      }
      if (trimmed.includes("://") || (!/\s/.test(trimmed) && trimmed.includes("."))) {
        return trimmed.includes("://") ? trimmed : `https://${trimmed}/`;
      }
      if (engine === "bing") {
        const q = encodeURIComponent(trimmed).replace(/%20/g, "+");
        const form = surface === "new_tab" ? "FORM=LERTIVAINT_NTP" : "FORM=LERTIVAINT";
        return `https://www.bing.com/search?q=${q}&${form}`;
      }
      if (engine === "duck_duck_go") {
        return `https://duckduckgo.com/?q=${encodeURIComponent(trimmed)}`;
      }
      return `https://${trimmed.replace(/\s+/g, "%20")}/`;
    };

    const state = structuredClone(shell);
    window.__searchProviderInvokeLog = [];
    window.__searchProviderLastNavigate = null;

    window.__TAURI__ = {
      core: {
        invoke: async (cmd, args = {}) => {
          window.__searchProviderInvokeLog.push({ cmd, args });
          if (cmd === "shell_snapshot") return state;
          if (cmd === "shell_update_settings") {
            state.settings = { ...state.settings, ...args.settings };
            return state;
          }
          if (cmd === "shell_search_provider_status") {
            const engine = state.settings?.search_engine ?? "bing";
            return {
              contract: "search-provider-revenue-mode-v1",
              provider: engine,
              revenue_mode: "off",
              pc_configured: false,
              revenue_eligible: false,
              dispatch_count: 0,
              release_channel: "stable",
            };
          }
          if (cmd === "shell_eu_search_choice_status") {
            const completed = state.settings?.eu_search_engine_choice_completed === true;
            return {
              contract: "search-eu-choice-v1",
              required: !completed,
              region_iso: "DE",
              completed,
            };
          }
          if (cmd === "shell_complete_eu_search_choice") {
            state.settings.search_engine = args.searchEngine ?? "bing";
            state.settings.eu_search_engine_choice_completed = true;
            return state;
          }
          if (cmd === "shell_resolve_omnibox_input") {
            return resolveOmnibox(args.raw, state, args.surface);
          }
          if (cmd === "navigate") {
            if (window.__searchProviderNavigateFail) {
              throw new Error("offline navigation blocked");
            }
            const url = args.url;
            window.__searchProviderLastNavigate = url;
            state.active_location = url;
            state.tabs = state.tabs.map((t) =>
              t.is_active ? { ...t, location: url, title: url } : t,
            );
            return {
              location: url,
              document_title: url,
              tab_kind: "web",
              use_iframe: true,
            };
          }
          if (cmd === "shell_session_restore_snapshot") {
            return { tab_count: state.tabs.length, persist_version: 39 };
          }
          if (cmd === "shell_chrome_parity_status") {
            return {
              chrome_parity_contract: "cpf4-r5-v1",
              cpf4r0_daily_contract: "cpf4r0-daily-v1",
              daily_driver_contract_ready: true,
              daily_driver_mac_ready: false,
              daily_driver_golden_flows: [],
            };
          }
          if (cmd === "shell_omnibox_parity_status") {
            return {
              cpf4r1_omnibox_contract: "cpf4r1-omnibox-v1",
              ranking_ready: true,
              chip_modes_ready: true,
            };
          }
          if (cmd === "shell_engine_status") {
            return { app_version: "0.0.40" };
          }
          if (cmd === "shell_build_identity") {
            return { ui_main_cache_query: "search-provider-f5" };
          }
          return state;
        },
      },
    };
  }, BASE_SHELL);
});

test("F5.1 search engine change persists via shell_update_settings", async ({ page }) => {
  await page.goto("/");
  await page.locator("#chrome-overflow-toggle").click();
  await page.locator('[data-shell-action="openShellSettingsPanel"]').click();
  const engine = page.locator("#settings-search-engine");
  await expect(engine).toBeVisible({ timeout: 15_000 });
  await engine.selectOption("duck_duck_go");
  await page.waitForTimeout(500);
  await expect
    .poll(async () =>
      page.evaluate(() =>
        (window.__searchProviderInvokeLog ?? []).some(
          (e) =>
            e.cmd === "shell_update_settings" &&
            e.args?.settings?.search_engine === "duck_duck_go",
        ),
      ),
    )
    .toBe(true);
});

test("F5.2 NTP resolve uses Bing while profile menu is open", async ({ page }) => {
  await page.goto("/");
  await page.locator("#shell-profile-badge").click();
  await expect(page.locator("#chrome-profile-menu")).toBeVisible();
  await page.evaluate(() => {
    window.postMessage(
      { type: "lertivaint-navigate-raw", raw: "lertiva explorer", surface: "new_tab" },
      "*",
    );
  });
  await expect
    .poll(async () => page.evaluate(() => window.__searchProviderLastNavigate ?? ""))
    .toContain("bing.com/search");
  await expect
    .poll(async () => page.evaluate(() => window.__searchProviderLastNavigate ?? ""))
    .toContain("FORM=LERTIVAINT_NTP");
});

test("F5.5 navigate failure surfaces nav-error", async ({ page }) => {
  await page.goto("/");
  await page.evaluate(() => {
    window.__searchProviderNavigateFail = true;
  });
  await page.locator("#omnibox").fill("https://offline.test/");
  await page.locator("#nav-form").evaluate((form) => form.requestSubmit());
  const err = page.locator("#nav-error");
  await expect(err).not.toBeEmpty({ timeout: 10_000 });
  await expect(err).toContainText(/offline|blocked|navigation/i);
});

test("F5 overflow shows search revenue off ribbon", async ({ page }) => {
  await page.goto("/");
  await page.locator("#chrome-overflow-toggle").click();
  const rev = page.locator("#chrome-overflow-search-revenue");
  await expect(rev).toBeVisible();
  await expect(rev).toContainText(/revenue|gelir/i);
});

test("F6.2 EU search choice dialog completes with Bing", async ({ page }) => {
  await page.addInitScript((shell) => {
    const state = structuredClone(shell);
    state.settings.eu_search_engine_choice_completed = false;
    state.settings.search_engine = "duck_duck_go";
    window.__EU_CHOICE_PICKED__ = null;
    window.__TAURI__ = {
      core: {
        invoke: async (cmd, args = {}) => {
          if (cmd === "shell_snapshot") return state;
          if (cmd === "shell_eu_search_choice_status") {
            return {
              contract: "search-eu-choice-v1",
              required: true,
              region_iso: "DE",
              completed: false,
            };
          }
          if (cmd === "shell_complete_eu_search_choice") {
            window.__EU_CHOICE_PICKED__ = args.searchEngine;
            state.settings.search_engine = args.searchEngine;
            state.settings.eu_search_engine_choice_completed = true;
            return state;
          }
          if (cmd === "shell_search_provider_status") {
            return {
              contract: "search-provider-revenue-mode-v1",
              provider: state.settings.search_engine,
              revenue_mode: "off",
              pc_configured: false,
              revenue_eligible: false,
              dispatch_count: 0,
              release_channel: "stable",
            };
          }
          if (cmd === "shell_session_restore_snapshot") {
            return { tab_count: state.tabs.length, persist_version: 39 };
          }
          if (cmd === "shell_chrome_parity_status") {
            return { daily_driver_contract_ready: true };
          }
          if (cmd === "shell_omnibox_parity_status") {
            return { ranking_ready: true };
          }
          if (cmd === "shell_engine_status") {
            return { app_version: "0.0.40" };
          }
          return state;
        },
      },
    };
  }, BASE_SHELL);
  await page.goto("/");
  const dlg = page.locator("#chrome-eu-search-choice");
  await expect(dlg).toBeVisible({ timeout: 15_000 });
  await page.locator('[data-eu-search-choice="bing"]').click();
  await expect(dlg).toHaveClass(/hidden/);
  await expect
    .poll(async () => page.evaluate(() => window.__EU_CHOICE_PICKED__ ?? ""))
    .toBe("bing");
});