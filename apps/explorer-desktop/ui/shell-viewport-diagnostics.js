/**
 * Kabuk viewport / oturum geri yükleme alan teşhisi (Safari+OSR günlük sürücü).
 * Saf UI mantığı; Playwright ve verify script’leri buradan beslenir.
 */

const LOCAL_START_HINTS = [
  "newtab.lertivaint",
  "about:newtab",
  "start.html",
  "chrome://downloads",
  "chrome://history",
  "chrome://settings/content",
  "chrome://fluidity",
];

export function isLocalStartPageUrl(location) {
  const lower = String(location ?? "")
    .trim()
    .toLowerCase();
  if (!lower) {
    return true;
  }
  return LOCAL_START_HINTS.some((h) => lower.includes(h) || lower === h);
}

/**
 * @param {{
 *   committedUrl?: string,
 *   frameVisible?: boolean,
 *   osrVisible?: boolean,
 *   progressiveHoldFrame?: boolean,
 *   shellNtp?: boolean,
 *   osrShmTabId?: number | string | null,
 *   activeTabId?: number | string | null,
 *   restoreBannerVisible?: boolean,
 *   restoreBannerFixedOverlay?: boolean,
 * }} input
 */
export function evaluateViewportFieldIssues(input = {}) {
  const issues = [];
  const committedUrl = String(input.committedUrl ?? "").trim();
  const external = committedUrl && !isLocalStartPageUrl(committedUrl);

  if (external && input.frameVisible) {
    issues.push("committed_web_url_iframe_visible");
  }
  if (external && input.progressiveHoldFrame) {
    issues.push("committed_web_url_progressive_ntp_hold");
  }
  if (external && input.shellNtp) {
    issues.push("committed_web_url_shell_ntp_dataset");
  }
  if (
    input.activeTabId != null &&
    input.osrShmTabId != null &&
    String(input.activeTabId) !== String(input.osrShmTabId)
  ) {
    issues.push("osr_shm_tab_id_mismatch");
  }
  if (input.restoreBannerVisible && input.restoreBannerFixedOverlay) {
    issues.push("session_restore_banner_fixed_over_osr");
  }

  return {
    ok: issues.length === 0,
    issues,
    committed_url: committedUrl || null,
    external,
  };
}

export function parseOsrShmTabId(osrFullShmPath) {
  const path = String(osrFullShmPath ?? "");
  const m = path.match(/lertivaint-osr-(\d+)/);
  return m ? m[1] : null;
}