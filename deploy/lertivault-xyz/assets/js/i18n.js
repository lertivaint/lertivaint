const STRINGS = {
  en: {
    "meta.title": "Lertivaint Explorer — Modular browser platform",
    "meta.description":
      "Enterprise-grade modular browser built on Rust. Secure shell, embed engine, and Lertiva integrations.",
    "skip": "Skip to content",
    "brand": "Lertivaint Explorer",
    "badge": "Premium · v0.0.43",
    "updates.title": "Dev updates",
    "updates.lead":
      "The Explorer app compares its version to this vitrin manifest and updater-dev.json; download again when the banner appears.",
    "updates.updater-link": "View updater-dev.json",
    "integrations.title": "Integrations (Phase 4)",
    "integrations.lead":
      "Desktop shell ships enterprise extensions sideload, localhost DevTools, local-first PWA/sync stubs, and a documented mobile parity table.",
    "integrations.1.title": "Extensions",
    "integrations.1.body":
      "Policy list + sideload acknowledgement — open Integrations hub in the app chrome.",
    "integrations.2.title": "DevTools",
    "integrations.2.body":
      "Inspector on 127.0.0.1 after security ack; health check from the DevTools panel.",
    "integrations.3.title": "PWA & Sync",
    "integrations.3.body":
      "Reading list export/import and optional cloud sync stub; PWA install is opt-in.",
    "engine.title": "Embed engine (Phase 3)",
    "engine.lead":
      "Unsigned Mac builds preview HTTPS sites via the shell iframe; full Chromium Embedded Framework packaging is staged on Intel macOS 11+ hosts.",
    "engine.1.title": "macOS CEF bundle",
    "engine.1.body":
      "Run stage-macos-cef-for-bundle.sh on your Mac, then publish-vitrin-macos-unsigned.sh. See docs/VITRIN_MACOS_PIPELINE.md.",
    "engine.2.title": "Daily preview",
    "engine.2.body":
      "Try MDN, Wikipedia, and GitHub from the in-app start page or Settings → Engine & security smoke URLs.",
    "engine.3.title": "Sandbox roadmap",
    "engine.3.body":
      "Process sandbox and site isolation (C4) ship on the production motor path; policy-ready core is already in main.",
    "showcase.caption":
      "Premium shell — tabs, omnibox, side panels, and a policy-ready Rust core. Built for daily driver parity.",
    "hero.title": "Browse with a modular, integration-first platform",
    "hero.lead":
      "Lertivaint Explorer combines a hardened Rust core with a modern shell and embed engine roadmap — built for teams that need policy, performance, and Lertiva workflows.",
    "cta.download": "Download for Mac",
    "cta.releases": "All builds",
    "cta.notes": "Release notes",
    "cta.docs": "Documentation",
    "hero.list.1": "Tab shell, omnibox, bookmarks, and keyboard-first UX",
    "hero.list.2": "Process isolation and policy-ready architecture",
    "hero.list.3": "Designed for global distribution and signed releases",
    "features.title": "Built for production paths",
    "features.1.title": "Security by design",
    "features.1.body": "STRIDE-modeled threat surface, sandbox roadmap, and auditable verify gates.",
    "features.2.title": "Global delivery",
    "features.2.body": "Static release channel, checksum-ready artifacts, and CDN-friendly assets.",
    "features.3.title": "Open engineering",
    "features.3.body": "Verifiable milestones, scripted quality gates, and transparent merge trains.",
    "download.title": "Downloads",
    "download.platform": "Platform",
    "download.file": "File",
    "download.action": "Action",
    "download.empty":
      "No signed macOS build is published yet. Uploads appear in the table below when ready.",
    "download.chromeWave":
      "Shell Option A (side-panel inert, wave option-a-p19-p30, P31 on main) is complete in source; desktop .dmg is the next milestone.",
    "download.chromeA11yWave":
      "Side-panel a11y wave (side-panel-a11y-p32-p35, P36 on main; close Escape labels P37) is complete in source.",
    "download.chromeWaveMarkers":
      "Shell exposes dual wave markers on startup (inert + a11y data attributes, P38 #750 on main).",
    "download.chromeWaveMarkersSync":
      "Wave markers refresh on every side-panel a11y sync (P39 #752 on main).",
    "download.chromeShellWavesTour":
      "Shell wave manifest exposed for tours as window.__chromeShellWaves (P40 #754 on main).",
    "download.chromeShellWavesTourStamp":
      "Shell tour wave stamp on html and manifest (shell-waves-tour-v1, P41 #756 on main).",
    "download.chromeWaveMarkersSyncHtml":
      "Side-panel wave markers sync version on html (data-chrome-side-panel-wave-markers-sync v1, P42 #758 on main).",
    "download.chromeShellWavesManifest":
      "Shell waves manifest bundle id on html and tour (shell-waves-manifest-v1, P43 #760 on main).",
    "download.chromeShellWavesSnapshot":
      "Shell waves tour snapshot for html/manifest parity (window.__chromeShellWavesSnapshot, P44 #762 on main).",
    "download.chromeShellWavesSnapshotWave":
      "Snapshot wave stamp on html and manifest (shell-waves-snapshot-v1, P45 #764 on main).",
    "download.chromeShellWavesParity":
      "Shell waves snapshot checks manifest/html alignment (parityOk, P46 #766 on main).",
    "download.chromeShellWavesParityWave":
      "Parity wave stamp on html and manifest (shell-waves-parity-v1, P47 #768 on main).",
    "download.chromeShellWavesProgram":
      "Chrome/Firefox daily-driver shell wave program sealed (shell-waves-program-v1, P50 #771 on main).",
    "download.endUserLinuxRelease":
      "Linux dev binary on vitrin (unsigned, SHA256 in manifest).",
    "download.endUserMacRelease":
      "macOS unsigned .dmg on vitrin — first open: right-click → Open. Dev updates: re-download when manifest version changes (see docs/VITRIN_DEV_UPDATES.md).",
    "download.note": "Gatekeeper may require right-click → Open for unsigned dev builds.",
    "footer.rights": "© Lertivaint. All rights reserved.",
    "footer.dev": "Internal development channel — not a public production SLA.",
  },
  tr: {
    "meta.title": "Lertivaint Explorer — Modüler tarayıcı platformu",
    "meta.description":
      "Rust çekirdekli kurumsal modüler tarayıcı. Güvenli kabuk, gömülü motor ve Lertiva entegrasyonları.",
    "skip": "İçeriğe geç",
    "brand": "Lertivaint Explorer",
    "badge": "Premium · v0.0.43",
    "updates.title": "Dev güncellemeleri",
    "updates.lead":
      "Explorer uygulaması sürümünü vitrin manifest ve updater-dev.json ile karşılaştırır; banner görününce yeniden indirin.",
    "updates.updater-link": "updater-dev.json görüntüle",
    "integrations.title": "Entegrasyonlar (Faz 4)",
    "integrations.lead":
      "Masaüstü kabukta kurumsal uzantı sideload, localhost DevTools, yerel-öncelikli PWA/sync stub ve mobil parite tablosu.",
    "integrations.1.title": "Uzantılar",
    "integrations.1.body":
      "Politika listesi + sideload onayı — uygulama chrome’unda Entegrasyonlar hub’ı.",
    "integrations.2.title": "DevTools",
    "integrations.2.body":
      "Güvenlik onayı sonrası 127.0.0.1 inspector; DevTools panelinden sağlık kontrolü.",
    "integrations.3.title": "PWA ve Sync",
    "integrations.3.body":
      "Okuma listesi dışa/içe aktarma ve isteğe bağlı bulut sync stub; PWA kurulum opt-in.",
    "engine.title": "Gömülü motor (Faz 3)",
    "engine.lead":
      "İmzasız Mac derlemeleri HTTPS siteleri kabuk iframe ile önizler; tam CEF paketi Intel macOS 11+ üzerinde stage edilir.",
    "engine.1.title": "macOS CEF paketi",
    "engine.1.body":
      "Mac’te stage-macos-cef-for-bundle.sh, ardından publish-vitrin-macos-unsigned.sh. Bkz. docs/VITRIN_MACOS_PIPELINE.md.",
    "engine.2.title": "Günlük önizleme",
    "engine.2.body":
      "MDN, Vikipedi ve GitHub’ı uygulama start sayfasından veya Ayarlar → Motor ve güvenlik duman URL’lerinden deneyin.",
    "engine.3.title": "Sandbox yol haritası",
    "engine.3.body":
      "İşlem sandbox ve site izolasyonu (C4) üretim motor yolunda; politika hazır çekirdek main’de.",
    "showcase.caption":
      "Premium kabuk — sekmeler, omnibox, yan paneller ve politika hazır Rust çekirdeği. Günlük kullanım için.",
    "hero.title": "Modüler, entegrasyon odaklı tarayıcı platformu",
    "hero.lead":
      "Lertivaint Explorer; sertleştirilmiş Rust çekirdeği, modern kabuk ve gömülü motor yol haritasını bir araya getirir — politika, performans ve Lertiva iş akışları için.",
    "cta.download": "Mac için indir",
    "cta.releases": "Tüm derlemeler",
    "cta.notes": "Sürüm notları",
    "cta.docs": "Dokümantasyon",
    "hero.list.1": "Sekme kabuğu, omnibox, yer imleri, klavye odaklı UX",
    "hero.list.2": "Süreç izolasyonu ve politika hazır mimari",
    "hero.list.3": "Küresel dağıtım ve imzalı sürümler için tasarlandı",
    "features.title": "Üretim yoluna hazır",
    "features.1.title": "Güvenlik odaklı",
    "features.1.body": "STRIDE threat model, sandbox yol haritası ve denetlenebilir verify kapıları.",
    "features.2.title": "Küresel dağıtım",
    "features.2.body": "Statik sürüm kanalı, checksum’a hazır artefaktlar, CDN dostu dosyalar.",
    "features.3.title": "Açık mühendislik",
    "features.3.body": "Doğrulanabilir kilometre taşları, script kapıları, şeffaf merge hatları.",
    "download.title": "İndirmeler",
    "download.platform": "Platform",
    "download.file": "Dosya",
    "download.action": "İşlem",
    "download.empty":
      "Henüz imzalı macOS build yayımlanmadı. Yükleme sonrası tabloda görünür.",
    "download.chromeWave":
      "Kabukta Option A (yan panel inert, option-a-p19-p30, P31 main) kaynakta tamam; sıradaki kilometre taşı masaüstü .dmg.",
    "download.chromeA11yWave":
      "Yan panel a11y dalgası (side-panel-a11y-p32-p35, P36 main; kapat Escape P37) kaynakta tamam.",
    "download.chromeWaveMarkers":
      "Kabuk çift dalga işaretini açılışta yazar (inert + a11y data öznitelikleri, P38 #750 main).",
    "download.chromeWaveMarkersSync":
      "Dalga işaretleri her yan panel a11y senkronunda yenilenir (P39 #752 main).",
    "download.chromeShellWavesTour":
      "Kabuk dalga manifesti tur için window.__chromeShellWaves ile yayınlanır (P40 #754 main).",
    "download.chromeShellWavesTourStamp":
      "Kabuk tur dalga mührü html ve manifest üzerinde (shell-waves-tour-v1, P41 #756 main).",
    "download.chromeWaveMarkersSyncHtml":
      "Yan panel dalga işaretleri sync sürümü html üzerinde (data-chrome-side-panel-wave-markers-sync v1, P42 #758 main).",
    "download.chromeShellWavesManifest":
      "Kabuk dalga manifest paket kimliği html ve turda (shell-waves-manifest-v1, P43 #760 main).",
    "download.chromeShellWavesSnapshot":
      "Kabuk dalga tur anlık görüntüsü html/manifest uyumu (window.__chromeShellWavesSnapshot, P44 #762 main).",
    "download.chromeShellWavesSnapshotWave":
      "Snapshot dalga işareti html ve manifest üzerinde (shell-waves-snapshot-v1, P45 #764 main).",
    "download.chromeShellWavesParity":
      "Kabuk dalga anlık görüntüsü manifest/html uyumunu doğrular (parityOk, P46 #766 main).",
    "download.chromeShellWavesParityWave":
      "Parity dalga işareti html ve manifest üzerinde (shell-waves-parity-v1, P47 #768 main).",
    "download.chromeShellWavesProgram":
      "Chrome/Firefox günlük sürücü kabuk dalga programı mühürlendi (shell-waves-program-v1, P50 #771 main).",
    "download.endUserLinuxRelease":
      "Linux dev binary vitrinde (imzasız, SHA256 manifest’te).",
    "download.endUserMacRelease":
      "macOS imzasız .dmg vitrinde — ilk açılış: Sağ tık → Aç. Dev güncelleme: manifest sürümü değişince sayfadan tekrar indirin (bkz. VITRIN_DEV_UPDATES.md).",
    "download.note": "İmzasız geliştirme build’lerinde Gatekeeper için Sağ tık → Aç gerekebilir.",
    "footer.rights": "© Lertivaint. Tüm hakları saklıdır.",
    "footer.dev": "Dahili geliştirme kanalı — genel SLA değildir.",
  },
};

const STORAGE_KEY = "lertivault-lang";
const SUPPORTED = ["en", "tr"];

function detectLang() {
  const stored = localStorage.getItem(STORAGE_KEY);
  if (stored && SUPPORTED.includes(stored)) return stored;
  const nav = (navigator.language || "en").toLowerCase();
  return nav.startsWith("tr") ? "tr" : "en";
}

function applyLang(lang) {
  const dict = STRINGS[lang] || STRINGS.en;
  document.documentElement.lang = lang;
  document.querySelectorAll("[data-i18n]").forEach((el) => {
    const key = el.getAttribute("data-i18n");
    const val = dict[key];
    if (val == null) return;
    if (el.tagName === "META") {
      el.setAttribute("content", val);
    } else {
      el.textContent = val;
    }
  });
  document.querySelectorAll("[data-i18n-attr]").forEach((el) => {
    const spec = el.getAttribute("data-i18n-attr");
    const [attr, key] = spec.split(":");
    const val = dict[key];
    if (val) el.setAttribute(attr, val);
  });
  document.querySelectorAll(".lang-switch button").forEach((btn) => {
    const btnLang = btn.getAttribute("data-lang");
    btn.setAttribute("aria-pressed", btnLang === lang ? "true" : "false");
  });
  localStorage.setItem(STORAGE_KEY, lang);
}

async function loadReleases() {
  const tbody = document.getElementById("release-rows");
  if (!tbody) return;
  const devMode = new URLSearchParams(location.search).get("dev") === "1";
  try {
    const res = await fetch("/releases/manifest.json", { cache: "no-store" });
    if (!res.ok) throw new Error("no manifest");
    const data = await res.json();
    const items = data.releases || [];
    const emptyEl = document.getElementById("download-empty");
    const waveEl = document.getElementById("download-chrome-wave");
    const a11yWaveEl = document.getElementById("download-chrome-a11y-wave");
    const markersEl = document.getElementById("download-chrome-wave-markers");
    const markersSyncEl = document.getElementById("download-chrome-wave-markers-sync");
    const shellWavesTourEl = document.getElementById("download-chrome-shell-waves-tour");
    const shellWavesTourStampEl = document.getElementById(
      "download-chrome-shell-waves-tour-stamp",
    );
    const waveMarkersSyncHtmlEl = document.getElementById(
      "download-chrome-wave-markers-sync-html",
    );
    const shellWavesManifestEl = document.getElementById("download-chrome-shell-waves-manifest");
    const shellWavesSnapshotEl = document.getElementById("download-chrome-shell-waves-snapshot");
    const shellWavesSnapshotWaveEl = document.getElementById(
      "download-chrome-shell-waves-snapshot-wave",
    );
    const shellWavesParityEl = document.getElementById("download-chrome-shell-waves-parity");
    const shellWavesParityWaveEl = document.getElementById(
      "download-chrome-shell-waves-parity-wave",
    );
    const shellWavesProgramEl = document.getElementById("download-chrome-shell-waves-program");
    const endUserLinuxEl = document.getElementById("download-end-user-linux-release");
    const endUserMacEl = document.getElementById("download-end-user-mac-release");
    const lang = detectLang();
    if (devMode && data.product?.chromeInertWave && waveEl) {
      const msg = STRINGS[lang]?.["download.chromeWave"] ?? STRINGS.en["download.chromeWave"];
      waveEl.textContent = msg;
      waveEl.classList.remove("hidden");
    }
    if (devMode && data.product?.chromeA11yWave && a11yWaveEl) {
      const msg =
        STRINGS[lang]?.["download.chromeA11yWave"] ?? STRINGS.en["download.chromeA11yWave"];
      a11yWaveEl.textContent = msg;
      a11yWaveEl.classList.remove("hidden");
    }
    if (devMode && data.product?.chromeWaveMarkersPr && markersEl) {
      const msg =
        STRINGS[lang]?.["download.chromeWaveMarkers"] ??
        STRINGS.en["download.chromeWaveMarkers"];
      markersEl.textContent = msg;
      markersEl.classList.remove("hidden");
    }
    if (devMode && data.product?.chromeWaveMarkersSyncPr && markersSyncEl) {
      const msg =
        STRINGS[lang]?.["download.chromeWaveMarkersSync"] ??
        STRINGS.en["download.chromeWaveMarkersSync"];
      markersSyncEl.textContent = msg;
      markersSyncEl.classList.remove("hidden");
    }
    if (devMode && data.product?.chromeShellWavesTourPr && shellWavesTourEl) {
      const msg =
        STRINGS[lang]?.["download.chromeShellWavesTour"] ??
        STRINGS.en["download.chromeShellWavesTour"];
      shellWavesTourEl.textContent = msg;
      shellWavesTourEl.classList.remove("hidden");
    }
    if (devMode && data.product?.chromeShellWavesTourStampPr && shellWavesTourStampEl) {
      const msg =
        STRINGS[lang]?.["download.chromeShellWavesTourStamp"] ??
        STRINGS.en["download.chromeShellWavesTourStamp"];
      shellWavesTourStampEl.textContent = msg;
      shellWavesTourStampEl.classList.remove("hidden");
    }
    if (devMode && data.product?.chromeWaveMarkersSyncHtmlPr && waveMarkersSyncHtmlEl) {
      const msg =
        STRINGS[lang]?.["download.chromeWaveMarkersSyncHtml"] ??
        STRINGS.en["download.chromeWaveMarkersSyncHtml"];
      waveMarkersSyncHtmlEl.textContent = msg;
      waveMarkersSyncHtmlEl.classList.remove("hidden");
    }
    if (devMode && data.product?.chromeShellWavesManifestPr && shellWavesManifestEl) {
      const msg =
        STRINGS[lang]?.["download.chromeShellWavesManifest"] ??
        STRINGS.en["download.chromeShellWavesManifest"];
      shellWavesManifestEl.textContent = msg;
      shellWavesManifestEl.classList.remove("hidden");
    }
    if (devMode && data.product?.chromeShellWavesSnapshotPr && shellWavesSnapshotEl) {
      const msg =
        STRINGS[lang]?.["download.chromeShellWavesSnapshot"] ??
        STRINGS.en["download.chromeShellWavesSnapshot"];
      shellWavesSnapshotEl.textContent = msg;
      shellWavesSnapshotEl.classList.remove("hidden");
    }
    if (devMode && data.product?.chromeShellWavesSnapshotWavePr && shellWavesSnapshotWaveEl) {
      const msg =
        STRINGS[lang]?.["download.chromeShellWavesSnapshotWave"] ??
        STRINGS.en["download.chromeShellWavesSnapshotWave"];
      shellWavesSnapshotWaveEl.textContent = msg;
      shellWavesSnapshotWaveEl.classList.remove("hidden");
    }
    if (devMode && data.product?.chromeShellWavesParityPr && shellWavesParityEl) {
      const msg =
        STRINGS[lang]?.["download.chromeShellWavesParity"] ??
        STRINGS.en["download.chromeShellWavesParity"];
      shellWavesParityEl.textContent = msg;
      shellWavesParityEl.classList.remove("hidden");
    }
    if (devMode && data.product?.chromeShellWavesParityWavePr && shellWavesParityWaveEl) {
      const msg =
        STRINGS[lang]?.["download.chromeShellWavesParityWave"] ??
        STRINGS.en["download.chromeShellWavesParityWave"];
      shellWavesParityWaveEl.textContent = msg;
      shellWavesParityWaveEl.classList.remove("hidden");
    }
    if (devMode && data.product?.chromeShellWavesProgramPr && shellWavesProgramEl) {
      const msg =
        STRINGS[lang]?.["download.chromeShellWavesProgram"] ??
        STRINGS.en["download.chromeShellWavesProgram"];
      shellWavesProgramEl.textContent = msg;
      shellWavesProgramEl.classList.remove("hidden");
    }
    if (data.product?.linuxVitrinRelease && endUserLinuxEl) {
      const msg =
        STRINGS[lang]?.["download.endUserLinuxRelease"] ??
        STRINGS.en["download.endUserLinuxRelease"];
      endUserLinuxEl.textContent = msg;
      endUserLinuxEl.classList.remove("hidden");
    }
    if (data.product?.macVitrinRelease && endUserMacEl) {
      const msg =
        STRINGS[lang]?.["download.endUserMacRelease"] ??
        STRINGS.en["download.endUserMacRelease"];
      endUserMacEl.textContent = msg;
      endUserMacEl.classList.remove("hidden");
    }
    const cardsEl = document.getElementById("download-cards");
    if (!items.length) return;
  if (cardsEl) {
      cardsEl.replaceChildren();
      cardsEl.hidden = false;
      for (const item of items) {
        const card = document.createElement("article");
        card.className = "download-card";
        const dlLabel =
          STRINGS[lang]?.["download.action"] ?? STRINGS.en["download.action"] ?? "Download";
        card.innerHTML = `
          <h3>${item.platform}</h3>
          <p class="meta">${item.version ? `v${item.version}` : ""}</p>
          <code>${item.filename}</code>
          <a class="btn btn-primary" href="${item.url}" download>${item.label || dlLabel}</a>
        `;
        cardsEl.appendChild(card);
      }
    }
    tbody.innerHTML = "";
    for (const item of items) {
      const tr = document.createElement("tr");
      tr.innerHTML = `
        <td>${item.platform}</td>
        <td><code>${item.filename}</code></td>
        <td><a class="btn btn-secondary" href="${item.url}" download>${item.label || "Download"}</a></td>
      `;
      tbody.appendChild(tr);
    }
    document.getElementById("download-empty")?.classList.add("hidden");
    applyVitrinHome(data.product, lang);
  } catch {
    /* keep empty state */
  }
}

function applyVitrinHome(product, lang) {
  if (!product) return;
  const home = product.vitrinHome;
  const ver = product.vitrinProductVersion ?? home?.badge?.replace(/^Premium · v/, "");
  const badgeEl =
    document.getElementById("vitrin-badge") || document.querySelector('[data-i18n="badge"]');
  if (badgeEl && (home?.badge || ver)) {
    badgeEl.textContent = home?.badge ?? `Premium · v${ver}`;
  }
  const statusEl = document.getElementById("vitrin-live-status");
  if (statusEl && home) {
    const msg = lang === "tr" ? home.tr : home.en;
    if (msg) {
      statusEl.textContent = msg;
      statusEl.classList.remove("hidden");
    }
  }
  const engineHint = document.getElementById("vitrin-engine-hint");
  if (engineHint && home) {
    const cef = product.macCefBundleStaged === true;
    const hint =
      lang === "tr"
        ? cef
          ? "Motor: CEF paketi vitrin dmg ile yayında (R3)."
          : "Motor: Mac R3 — CMake kurulumu sonrası mac-r3-cef-pipeline (bkz. #engine)."
        : cef
          ? "Engine: CEF bundle ships with the Mac dmg (R3)."
          : "Engine: Mac R3 — after CMake, run mac-r3-cef-pipeline (see #engine).";
    engineHint.textContent = hint;
    engineHint.hidden = false;
  }
  const engineLead = document.querySelector("#engine .lead");
  if (engineLead && home?.generatedAt) {
    const cef = product.macCefBundleStaged === true;
    engineLead.textContent =
      lang === "tr"
        ? cef
          ? "Güncellendi: canlı vitrin dmg CEF içerir; Big Sur Intel’de gerçek sayfa render."
          : "Güncellendi: kabuk ve yeni sekme yayında; tam motor Mac host’ta R3 hattı ile vitrine yansır."
        : cef
          ? "Updated: live Mac dmg includes CEF; real page render on Big Sur Intel."
          : "Updated: shell and new tab are live; full engine reaches vitrin via Mac R3 pipeline.";
  }
}

document.addEventListener("DOMContentLoaded", () => {
  const lang = detectLang();
  applyLang(lang);
  loadReleases();
  document.querySelectorAll(".lang-switch button").forEach((btn) => {
    btn.addEventListener("click", () => {
      const next = btn.getAttribute("data-lang");
      if (next) applyLang(next);
    });
  });
});