# Lertivaint Explorer — Türkçe (Fluent)
chrome-navigation-label = Tarayıcı araç çubuğu
skip-to-content = İçeriğe atla
omnibox-label = Adres veya arama
nav-go = Git
new-tab-label = Yeni sekme
tablist-label = Sekmeler
tab-close-label = { $title } sekmesini kapat
nav-back = Geri
nav-forward = İleri
nav-refresh = Yenile
nav-error-label = Navigasyon hatası
nav-error-generic = Sayfa yüklenemedi. Adresi kontrol edip yeniden deneyin.
nav-error-renderer =
    Sayfa henüz işlenemedi. explorer-renderer başlatın veya önizleme için LERTIVAINT_SHELL_IFRAME_FALLBACK=1 kullanın.
nav-error-texture =
    Renderer veya texture yolu başarısız ({ $detail }). docs/CEF_PRODUCTION.md yollarını kontrol edin veya iframe fallback kullanın.
shell-depth-idle = Kabuk derinlik: yükleniyor…
shell-depth-line =
    Kabuk derinlik: bookmarks={ $bookmarks } · zoom={ $zoom } · find={ $find } · group={ $group } · downloads={ $downloads } · session={ $session }
tab-example = Örnek
integration-panel-label = Lertiva entegrasyon önizleme
lertiva-presign-unconfigured =
    Üretim için object store presign yapılandırılmadı. LERTIVAINT_OBJECT_STORE_PRESIGN ve şablon kimlik bilgilerini ayarlayın.
lertiva-presign-error = Presign veya üretim kapısı kontrolü başarısız ({ $detail }).
integration-title = Entegrasyon
integration-title-arc = Lertiva Arc
integration-arc-section = Lertiva Arc çalışma alanı
arc-product-name = Lertiva Arc
arc-blurb-suffix = — arşiv grafı ({ $formats } · lertiva-archive 1.0.1).
arc-graph-label = Arc graf
json-summary = Ham JSON önizleme
content-frame-title = Sayfa içeriği
render-status-label = Renderer durumu
osr-caption-label = Off-screen render önizleme
osr-caption-frame =
    Çerçeve { $fw }×{ $fh } · önizleme { $pw }×{ $ph } · { $fmt }
osr-caption-fullres = tam çözünürlük (osr)
arc-node-label = Düğüm: { $label }
render-status-line =
    Renderer: { $backend } · { $fw }×{ $fh } · OSR { $osr_fmt } { $osr_bytes }B #{ $osr_hash } · pid#{ $pid }{ $extra }
render-status-cef-hash = · cef_hash={ $hash }
osr-caption-macos-metal = macOS Metal R3
osr-caption-macos-cpu = macOS tam kare CPU
render-status-dmabuf = · DMABUF { $hint }
render-status-prime = · PRIME fd={ $fd } { $status } stride={ $stride }
render-status-gpu = · GPU { $backend } { $format } { $status }
render-status-gpu-path = · { $path }
render-status-e2e-bind = · E2E bağlama { $bind }
render-status-e2e-metrics = · E2E metrik sigv4={ $sigv4 } wired={ $wired }
render-status-tauri-external = · Tauri dış { $label }
render-status-tauri-swapchain = · Swapchain { $label }
render-status-tauri-surface = · Yüzey { $label }
render-status-tauri-live-surface = · Canlı yüzey { $label }
render-status-tauri-live-attach = · Pencere bağlama { $label }
render-status-tauri-window-present = · Pencere present { $label }
render-status-tauri-win-swapchain = · Pencere swapchain { $label }
render-status-tauri-hw-present = · Donanım present { $label }
render-status-tauri-hw-hook = · Donanım hook { $label }
render-status-vulkan-present-queue = · Vulkan present { $label }
render-status-vulkan-present-wired = · Present kuyruk { $label }
render-status-vk-present-khr = · vkQueuePresentKHR { $label }
render-status-vk-present-khr-wired = · Present KHR { $label }
render-status-vk-loader-present = · Loader present { $label }
render-status-vk-loader-resolved = · Loader { $label }
render-status-vk-dlsym-present = · dlsym present { $label }
render-status-vk-dlsym-probe = · dlsym { $label }
render-status-vk-dispatch-present = · dispatch present { $label }
render-status-vk-dispatch-outcome = · dispatch { $label }
render-status-vk-hw-queue-submit = · HW queue submit { $label }
render-status-vk-hw-submit-outcome = · HW submit { $label }
render-status-vk-present-sync = · present sync { $label }
render-status-vk-present-sync-outcome = · sync { $label }
render-status-vk-acquire-next-image = · acquire { $label }
render-status-vk-acquire-outcome = · acquire image { $label }
render-status-vk-wsi-surface = · wsi { $label }
render-status-vk-wsi-outcome = · wsi { $platform } { $label }
render-status-vk-swapchain-extent = · swapchain extent { $label }
render-status-vk-swapchain-extent-outcome = · swapchain extent { $label }
render-status-vk-swapchain-image-count = · swapchain images { $label }
render-status-vk-swapchain-image-count-outcome = · minImages { $min } { $label }
render-status-vk-swapchain-recreate = · swapchain recreate { $label }
render-status-vk-swapchain-recreate-outcome = · recreate { $label }
render-status-vk-present-region = · present region { $label }
render-status-vk-present-region-outcome = · damage rect { $label }
render-status-vk-present-timing = · present timing { $label }
render-status-vk-present-timing-outcome = · frame p95 { $label }
render-status-vk-present-mode-fifo = · present FIFO { $label }
render-status-vk-present-mode-fifo-outcome = · vsync FIFO { $label }
render-status-vk-present-wait-idle = · wait idle { $label }
render-status-vk-present-wait-idle-outcome = · device drain { $label }
render-status-vk-present-fence-recycle = · fence recycle { $label }
render-status-vk-present-fence-recycle-outcome = · fence pool { $label }
render-status-vk-present-semaphore-pool = · semaphore pool { $label }
render-status-vk-present-semaphore-pool-outcome = · acquire ring { $label }
render-status-vk-present-shared-image = · shared image { $label }
render-status-vk-present-shared-image-outcome = · KHR shared { $label }
render-status-vk-present-compositor-layer = · compositor { $label }
render-status-vk-present-compositor-layer-outcome = · overlay plane { $label }
render-status-vk-present-hdr-metadata = · HDR { $label }
render-status-vk-present-hdr-metadata-outcome = · ST2086 { $label }
render-status-vk-present-color-space = · color space { $label }
render-status-vk-present-color-space-outcome = · VkColorSpace { $label }
render-status-vk-present-gamma-ramp = · gamma { $label }
render-status-vk-present-gamma-ramp-outcome = · VkGammaRamp { $label }
render-status-vk-present-eotf-curve = · EOTF { $label }
render-status-vk-present-eotf-curve-outcome = · PQ curve { $label }
render-status-vk-present-tonemap-lut = · tonemap { $label }
render-status-vk-present-tonemap-lut-outcome = · 3D LUT { $label }
render-status-vk-present-wide-gamut-matrix = · wide gamut { $label }
render-status-vk-present-wide-gamut-matrix-outcome = · BT.2020 { $label }
render-status-vk-present-chromatic-adaptation = · chromatic { $label }
render-status-vk-present-chromatic-adaptation-outcome = · Bradford { $label }
render-status-vk-present-white-point-trim = · white-point { $label }
render-status-vk-present-white-point-trim-outcome = · D65 trim { $label }
render-status-vk-present-contrast-reserve = · contrast { $label }
render-status-vk-present-contrast-reserve-outcome = · HDR headroom { $label }
render-status-vk-present-perceptual-quantizer = · PQ { $label }
render-status-vk-present-perceptual-quantizer-outcome = · ST.2084 { $label }
render-status-vk-present-hlg-ootf = · HLG { $label }
render-status-vk-present-hlg-ootf-outcome = · BT.2100 { $label }
render-status-vk-present-sdr-fallback-curve = · SDR fallback { $label }
render-status-vk-present-sdr-fallback-curve-outcome = · gamma curve { $label }
render-status-vk-present-display-mapping-lut = · display LUT { $label }
render-status-vk-present-display-mapping-lut-outcome = · 3D LUT { $label }
render-status-vk-present-metadata-embed-tag = · metadata { $label }
render-status-vk-present-metadata-embed-tag-outcome = · SEI tag { $label }
render-status-vk-present-frame-stamp-hash = · stamp { $label }
render-status-vk-present-frame-stamp-hash-outcome = · kare hash { $label }
render-status-vk-present-overlay-blend = · blend { $label }
render-status-vk-present-overlay-blend-outcome = · overlay { $label }
render-status-vk-present-damage-region-clip = · damage { $label }
render-status-vk-present-damage-region-clip-outcome = · bölge clip { $label }
render-status-vk-present-hdr-static-metadata = · HDR static { $label }
render-status-vk-present-hdr-static-metadata-outcome = · ST 2086 { $label }
render-status-vk-present-wait-idle-barrier = · idle barrier { $label }
render-status-vk-present-wait-idle-barrier-outcome = · vkDeviceWaitIdle { $label }
render-status-vk-present-fence-recycle-batch = · fence batch { $label }
render-status-vk-present-fence-recycle-batch-outcome = · vkFence pool { $label }
render-status-vk-present-semaphore-pool-warmup = · semaphore warmup { $label }
render-status-vk-present-semaphore-pool-warmup-outcome = · vkSemaphore pool { $label }
render-status-vk-present-shared-image-handoff = · shared handoff { $label }
render-status-vk-present-shared-image-handoff-outcome = · KHR shared handoff { $label }
render-status-vk-present-compositor-layer-submit = · compositor submit { $label }
render-status-vk-present-compositor-layer-submit-outcome = · overlay submit { $label }
render-status-vk-present-frame-latch-signal = · frame latch { $label }
render-status-vk-present-frame-latch-signal-outcome = · acquire latch { $label }
render-status-vk-present-display-refresh-tick = · refresh tick { $label }
render-status-vk-present-display-refresh-tick-outcome = · display tick { $label }
render-status-vk-present-vsync-arm = · vsync arm { $label }
render-status-vk-present-vsync-arm-outcome = · FIFO arm { $label }
render-status-vk-present-swapchain-retire-handshake = · swapchain emekliye ayırma { $label }
render-status-vk-present-swapchain-retire-handshake-outcome = · emekliye ayırma el sıkışması { $label }
render-status-vk-present-queue-drain-fence = · kuyruk boşaltma fence { $label }
render-status-vk-present-queue-drain-fence-outcome = · boşaltma fence { $label }
render-status-vk-present-queue-flush-barrier = · kuyruk flush bariyeri { $label }
render-status-vk-present-queue-flush-barrier-outcome = · flush bariyeri { $label }
render-status-vk-present-queue-idle-signal = · kuyruk idle sinyali { $label }
render-status-vk-present-queue-idle-signal-outcome = · idle sinyal { $label }
render-status-vk-present-queue-completion-fence = · kuyruk tamamlanma fence { $label }
render-status-vk-present-queue-completion-fence-outcome = · tamamlanma fence { $label }
render-status-vk-present-queue-teardown-signal = · kuyruk teardown sinyali { $label }
render-status-vk-present-queue-teardown-signal-outcome = · teardown sinyal { $label }
render-status-vk-present-queue-reset-barrier = · kuyruk reset barrier { $label }
render-status-vk-present-queue-reset-barrier-outcome = · reset barrier { $label }
render-status-vk-present-queue-reinit-handshake = · kuyruk reinit el sıkışması { $label }
render-status-vk-present-queue-reinit-handshake-outcome = · reinit el sıkışması { $label }
render-status-vk-present-queue-warm-resume-signal = · kuyruk warm resume { $label }
render-status-vk-present-queue-warm-resume-signal-outcome = · warm resume { $label }
render-status-vk-present-queue-device-relink-fence = · kuyruk device relink fence { $label }
render-status-vk-present-queue-device-relink-fence-outcome = · device relink fence { $label }
render-status-vk-present-queue-submit-relink-handshake = · kuyruk submit relink { $label }
render-status-vk-present-queue-submit-relink-handshake-outcome = · submit relink el sıkışması { $label }
render-status-vk-present-queue-present-resubmit-gate = · present resubmit gate { $label }
render-status-vk-present-queue-present-resubmit-gate-outcome = · resubmit gate { $label }
render-status-vk-present-queue-vsync-rearm-latch = · vsync rearm latch { $label }
render-status-vk-present-queue-vsync-rearm-latch-outcome = · vsync rearm { $label }
render-status-vk-present-queue-swapchain-tick-align = · swapchain tick align { $label }
render-status-vk-present-queue-swapchain-tick-align-outcome = · tick align { $label }
render-status-vk-present-queue-frame-pacing-latch = · frame pacing latch { $label }
render-status-vk-present-queue-frame-pacing-latch-outcome = · pacing latch { $label }
render-status-vk-present-queue-display-phase-lock = · display phase lock { $label }
render-status-vk-present-queue-display-phase-lock-outcome = · phase lock { $label }
render-status-vk-present-queue-refresh-cadence-gate = · refresh cadence gate { $label }
render-status-vk-present-queue-refresh-cadence-gate-outcome = · cadence gate { $label }
render-status-vk-present-queue-compositor-yield-gate = · compositor yield gate { $label }
render-status-vk-present-queue-compositor-yield-gate-outcome = · yield gate { $label }
render-status-vk-present-queue-submit-throttle-gate = · submit throttle gate { $label }
render-status-vk-present-queue-submit-throttle-gate-outcome = · throttle gate { $label }
render-status-vk-present-queue-retire-defer-gate = · retire defer gate { $label }
render-status-vk-present-queue-retire-defer-gate-outcome = · defer gate { $label }
render-status-vk-present-queue-swapchain-recycle-defer = · swapchain recycle defer { $label }
render-status-vk-present-queue-swapchain-recycle-defer-outcome = · recycle defer { $label }
render-status-vk-present-queue-present-idle-stretch = · present idle stretch { $label }
render-status-vk-present-queue-present-idle-stretch-outcome = · idle stretch { $label }
render-status-vk-present-queue-flush-stretch = · flush stretch { $label }
render-status-vk-present-queue-flush-stretch-outcome = · flush stretch { $label }
render-status-vk-present-queue-drain-stretch = · drain stretch { $label }
render-status-vk-present-queue-drain-stretch-outcome = · drain stretch { $label }
render-status-vk-present-queue-warmup-stretch = · warmup stretch { $label }
render-status-vk-present-queue-warmup-stretch-outcome = · warmup stretch { $label }
render-status-vk-present-queue-barrier-stretch = · barrier stretch { $label }
render-status-vk-present-queue-barrier-stretch-outcome = · barrier stretch { $label }
render-status-vk-present-queue-completion-stretch = · completion stretch { $label }
render-status-vk-present-queue-completion-stretch-outcome = · completion stretch { $label }
render-status-vk-present-queue-signal-stretch = · signal stretch { $label }
render-status-vk-present-queue-signal-stretch-outcome = · signal stretch { $label }
render-status-vk-present-queue-teardown-stretch = · teardown stretch { $label }
render-status-vk-present-queue-teardown-stretch-outcome = · teardown stretch { $label }
render-status-vk-present-queue-reset-stretch = · reset stretch { $label }
render-status-vk-present-queue-reset-stretch-outcome = · reset stretch { $label }
render-status-vk-present-queue-reinit-stretch = · reinit stretch { $label }
render-status-vk-present-queue-reinit-stretch-outcome = · reinit stretch { $label }
render-status-vk-present-queue-device-relink-stretch = · device relink stretch { $label }
render-status-vk-present-queue-device-relink-stretch-outcome = · device relink stretch { $label }
render-status-vk-present-queue-warm-resume-stretch = · warm resume stretch { $label }
render-status-vk-present-queue-warm-resume-stretch-outcome = · warm resume stretch { $label }
render-status-vk-present-queue-submit-relink-stretch = · submit relink stretch { $label }
render-status-vk-present-queue-submit-relink-stretch-outcome = · submit relink stretch { $label }
render-status-vk-present-queue-present-resubmit-stretch = · present resubmit stretch { $label }
render-status-vk-present-queue-present-resubmit-stretch-outcome = · present resubmit stretch { $label }
render-status-vk-present-queue-compositor-yield-stretch = · compositor yield stretch { $label }
render-status-vk-present-queue-compositor-yield-stretch-outcome = · compositor yield stretch { $label }
render-status-vk-present-queue-refresh-cadence-stretch = · refresh cadence stretch { $label }
render-status-vk-present-queue-refresh-cadence-stretch-outcome = · refresh cadence stretch { $label }
render-status-vk-present-queue-submit-throttle-stretch = · submit throttle stretch { $label }
render-status-vk-present-queue-submit-throttle-stretch-outcome = · submit throttle stretch { $label }
render-status-vk-present-queue-display-phase-lock-stretch = · display phase lock stretch { $label }
render-status-vk-present-queue-display-phase-lock-stretch-outcome = · display phase lock stretch { $label }
render-status-vk-present-queue-frame-pacing-latch-stretch = · frame pacing latch stretch { $label }
render-status-vk-present-queue-frame-pacing-latch-stretch-outcome = · frame pacing latch stretch { $label }
render-status-vk-present-queue-swapchain-tick-align-stretch = · swapchain tick align stretch { $label }
render-status-vk-present-queue-swapchain-tick-align-stretch-outcome = · swapchain tick align stretch { $label }
render-status-vk-present-queue-vsync-rearm-latch-stretch = · vsync rearm latch stretch { $label }
render-status-vk-present-queue-vsync-rearm-latch-stretch-outcome = · vsync rearm latch stretch { $label }
render-status-vk-present-queue-present-resubmit-gate-stretch = · present resubmit gate stretch { $label }
render-status-vk-present-queue-present-resubmit-gate-stretch-outcome = · present resubmit gate stretch { $label }
osr-caption-prime = · PRIME memfd={ $memfd }
osr-caption-gpu-staging = · GPU staging: { $hint }
extensions-panel-summary = Uzantılar (kurumsal)
extensions-sideload-warning =
    Kurumsal sideload yalnızca IT onayı ile. WebExtension mağazası kapalıdır.
extensions-ack-label = Sideload riskini kabul ediyorum
extensions-apply = Onayı kaydet
extensions-status-idle = Policy listesi yüklü; sideload onayı bekleniyor
extensions-status-ready = Sideload onayı kayıtlı
extensions-runtime-host-idle = Runtime host: sideload onayı gerekli
extensions-runtime-host-line =
    Runtime host ({ $id }): { $runtime } · local={ $storage } · sync={ $sync } · tab={ $tab } · action={ $action } · opts={ $options } · msg={ $message } · tabs={ $tabmsg } · cs={ $content }
osr-gpu-panel-summary = OSR → GPU
osr-gpu-panel-warning =
    Ekran dışı render: shm, dma-buf, WGPU bağlama ve CPU yedek yolu.
osr-gpu-depth-idle = OSR derinlik: yükleniyor…
osr-gpu-depth-line =
    OSR derinlik: bütçe={ $budget }ms · transport={ $transport } · prod={ $prod } · cpu={ $fallback } · gpu={ $gpu }
sdl-panel-summary = SDL (güvenlik yaşam döngüsü)
sdl-panel-warning =
    Cargo audit/deny, threat review damgası, bounty SLA ve haftalık güvenlik CI.
sdl-depth-idle = SDL derinlik: yükleniyor…
sdl-depth-line =
    SDL derinlik: sütun={ $pillars } · audit={ $audit } · deny={ $deny } · threat={ $threat } · bounty={ $bounty } · prod={ $prod }
distribution-panel-summary = Dağıtım
distribution-panel-warning =
    Release kanalı, updater endpoint ve imzalı release matrisi (verify’da secret yok).
distribution-depth-idle = Dağıtım derinlik: yükleniyor…
distribution-depth-line =
    Dağıtım derinlik: kanal={ $channel } · uyum={ $compatible } · updater={ $updater } · prod={ $prod } · katalog={ $catalog }
lertiva-integration-panel-summary = Lertiva entegrasyon
lertiva-integration-panel-warning =
    Zip / Arc / Page scheme, Bearer auth, tenant başlığı ve presign üretim kapısı.
lertiva-integration-depth-idle = Lertiva derinlik: yükleniyor…
lertiva-integration-depth-line =
    Lertiva derinlik: ürün={ $products } · zip={ $zip } · arc={ $arc } · page={ $page } · auth={ $auth } · prod={ $prod }
cef-engine-panel-summary = CEF motor
cef-engine-panel-warning =
    Chromium Embedded Framework: binary keşfi, subprocess modeli ve OSR üretim yolu.
cef-engine-depth-idle = CEF derinlik: yükleniyor…
cef-engine-depth-line =
    CEF derinlik: binary={ $present } · profiller={ $profiles } · aktif={ $profile } · paint={ $paint } · subprocess={ $subprocess }
sandbox-panel-summary = Sandbox
sandbox-panel-warning =
    Linux capability matrisi ve seccomp BPF; Windows/macOS stub aşaması.
sandbox-depth-idle = Sandbox derinlik: yükleniyor…
sandbox-depth-line =
    Sandbox derinlik: matrix={ $matrix } · bpf={ $bpf } · profile={ $profile } · site={ $site } · phase={ $phase }
web-compat-panel-summary = Web uyumluluk
web-compat-panel-warning =
    Fixture kataloğu CEF/Chromium motoru içindir; tam WPT matrisi değildir.
web-compat-gate-status = Fixture { $count } · production={ $ready }
web-compat-depth-idle = Web derinlik: yükleniyor…
web-compat-depth-line =
    Web derinlik: fixtures={ $fixtures } · categories={ $categories } · public={ $public } · features={ $features }
mobile-panel-summary = Mobil (v2)
mobile-v2-warning =
    Android/iOS MVP bu masaüstü kabuğundan yönetilmez; parite tablosu bilgi amaçlıdır.
mobile-gate-status = Parite %{ $ratio } · ship={ $ready }
mobile-depth-idle = Mobil derinlik: yükleniyor…
mobile-depth-line =
    Mobil derinlik: gesture={ $gesture } · safe={ $safe } · share={ $share } · link={ $link } · scope={ $scope }%
sync-cloud-ack-label = Bulut sync SSO stub uyarısını okudum
sync-cloud-enable-label = Bulut sync (opt-in)
sync-cloud-apply = Sync ayarını uygula
sync-depth-idle = Sync derinlik: PWA onayı bekleniyor
sync-depth-line =
    Derinlik: bookmarks={ $bookmarks } · bidirectional={ $bidirectional } · tabs={ $tabs } · cloud={ $cloud } · merge={ $merge }
sync-status-cloud-on = Bulut sync açık (stub)
sync-status-cloud-off = Bulut sync kapalı (local-first)
sync-auth-line = Auth stub: { $provider } · mod={ $local }
sync-local-first-active = Yerel-first: bulut sync kapalı; SSO stub gizli.
devtools-panel-summary = DevTools
devtools-security-warning =
    Uzaktan hata ayıklama yalnızca güvenilir ağlarda açılmalıdır. Varsayılan kapalıdır; önerilen bağlama: 127.0.0.1.
devtools-ack-label = Güvenlik uyarısını okudum
devtools-enable-label = Inspector portunu aç
devtools-port-label = Inspector portu
devtools-bind-line = Bağlama: { $host }:{ $port }
devtools-apply = Uygula
devtools-health-btn = Sağlık kontrolü
devtools-status-off = Kapalı
devtools-status-on = Açık · { $url }
devtools-status-blocked = Bağlama policy nedeniyle engellendi
devtools-health-open = Inspector portu yanıt veriyor
devtools-health-pending = Yapılandırıldı (dinleyici bekleniyor)
devtools-renderer-restarted = Renderer yeniden başlatıldı (DevTools env)
devtools-depth-idle = CDP derinlik: yükleniyor…
devtools-depth-line =
    CDP derinlik: domains={ $domains } · targets={ $targets } · protocol={ $protocol } · net={ $network } · console={ $console } · cmd={ $cmd }
pwa-panel-summary = PWA / Sync
pwa-local-first-warning =
    Yer imleri varsayılan olarak yalnızca bu cihazda (local-first). Bulut sync için ayrı opt-in gerekir.
pwa-ack-label = PWA kurulum uyarısını okudum
sync-profile-label = Profil kimliği
pwa-install-btn = PWA kaydet
reading-export-btn = Dışa aktar
reading-import-btn = İçe aktar
pwa-status-idle = Hazır
pwa-status-installed = Service worker kayıtlı
pwa-status-export = Dışa aktarma tamam ({ $count } öğe)
pwa-status-import = İçe aktarma tamam ({ $count } yeni)
