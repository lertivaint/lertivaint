# Lertivaint Explorer — English (Fluent)
chrome-navigation-label = Browser toolbar
skip-to-content = Skip to content
omnibox-label = Address or search
nav-go = Go
new-tab-label = New tab
tablist-label = Tabs
tab-close-label = Close tab { $title }
nav-back = Back
nav-forward = Forward
nav-refresh = Reload
nav-error-label = Navigation error
nav-error-generic = Navigation failed. Check the address and try again.
nav-error-renderer =
    Page could not be rendered yet. Start explorer-renderer or set LERTIVAINT_SHELL_IFRAME_FALLBACK=1 for iframe preview.
nav-error-texture =
    Renderer or texture pipeline failed ({ $detail }). Check CEF paths in docs/CEF_PRODUCTION.md or use iframe fallback.
shell-depth-idle = Shell depth: loading…
shell-depth-line =
    Shell depth: bookmarks={ $bookmarks } · zoom={ $zoom } · find={ $find } · group={ $group } · downloads={ $downloads } · session={ $session }
tab-example = Example
integration-panel-label = Lertiva integration preview
lertiva-presign-unconfigured =
    Object store presign is not configured for production. Set LERTIVAINT_OBJECT_STORE_PRESIGN and template credentials.
lertiva-presign-error = Presign or production gate check failed ({ $detail }).
integration-title = Integration
integration-title-arc = Lertiva Arc
integration-arc-section = Lertiva Arc workspace
arc-product-name = Lertiva Arc
arc-blurb-suffix = — archive graph ({ $formats } · lertiva-archive 1.0.1).
arc-graph-label = Arc graph
json-summary = Raw JSON preview
content-frame-title = Page content
render-status-label = Renderer status
osr-caption-label = Off-screen render preview
osr-caption-frame =
    Frame { $fw }×{ $fh } · preview { $pw }×{ $ph } · { $fmt }
osr-caption-fullres = full resolution (osr)
arc-node-label = Node: { $label }
render-status-line =
    Renderer: { $backend } · { $fw }×{ $fh } · OSR { $osr_fmt } { $osr_bytes }B #{ $osr_hash } · pid#{ $pid }{ $extra }
render-status-cef-hash = · cef_hash={ $hash }
osr-caption-macos-metal = macOS Metal R3
osr-caption-macos-cpu = macOS CPU full-frame
render-status-dmabuf = · DMABUF { $hint }
render-status-prime = · PRIME fd={ $fd } { $status } stride={ $stride }
render-status-gpu = · GPU { $backend } { $format } { $status }
render-status-gpu-path = · { $path }
render-status-e2e-bind = · E2E bind { $bind }
render-status-e2e-metrics = · E2E metrics sigv4={ $sigv4 } wired={ $wired }
render-status-tauri-external = · Tauri ext { $label }
render-status-tauri-swapchain = · Swapchain { $label }
render-status-tauri-surface = · Surface { $label }
render-status-tauri-live-surface = · Live surface { $label }
render-status-tauri-live-attach = · Window attach { $label }
render-status-tauri-window-present = · Window present { $label }
render-status-tauri-win-swapchain = · Win swapchain { $label }
render-status-tauri-hw-present = · HW present { $label }
render-status-tauri-hw-hook = · HW hook { $label }
render-status-vulkan-present-queue = · Vulkan present { $label }
render-status-vulkan-present-wired = · Present queue { $label }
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
render-status-vk-present-frame-stamp-hash-outcome = · frame hash { $label }
render-status-vk-present-overlay-blend = · blend { $label }
render-status-vk-present-overlay-blend-outcome = · overlay { $label }
render-status-vk-present-damage-region-clip = · damage { $label }
render-status-vk-present-damage-region-clip-outcome = · region clip { $label }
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
render-status-vk-present-swapchain-retire-handshake = · swapchain retire { $label }
render-status-vk-present-swapchain-retire-handshake-outcome = · retire handshake { $label }
render-status-vk-present-queue-drain-fence = · queue drain fence { $label }
render-status-vk-present-queue-drain-fence-outcome = · drain fence { $label }
render-status-vk-present-queue-flush-barrier = · queue flush barrier { $label }
render-status-vk-present-queue-flush-barrier-outcome = · flush barrier { $label }
render-status-vk-present-queue-idle-signal = · queue idle signal { $label }
render-status-vk-present-queue-idle-signal-outcome = · idle signal { $label }
render-status-vk-present-queue-completion-fence = · queue completion fence { $label }
render-status-vk-present-queue-completion-fence-outcome = · completion fence { $label }
render-status-vk-present-queue-teardown-signal = · queue teardown signal { $label }
render-status-vk-present-queue-teardown-signal-outcome = · teardown signal { $label }
render-status-vk-present-queue-reset-barrier = · queue reset barrier { $label }
render-status-vk-present-queue-reset-barrier-outcome = · reset barrier { $label }
render-status-vk-present-queue-reinit-handshake = · queue reinit handshake { $label }
render-status-vk-present-queue-reinit-handshake-outcome = · reinit handshake { $label }
render-status-vk-present-queue-warm-resume-signal = · queue warm resume { $label }
render-status-vk-present-queue-warm-resume-signal-outcome = · warm resume { $label }
render-status-vk-present-queue-device-relink-fence = · queue device relink fence { $label }
render-status-vk-present-queue-device-relink-fence-outcome = · device relink fence { $label }
render-status-vk-present-queue-submit-relink-handshake = · queue submit relink { $label }
render-status-vk-present-queue-submit-relink-handshake-outcome = · submit relink handshake { $label }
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
extensions-panel-summary = Extensions (enterprise)
extensions-sideload-warning =
    Enterprise sideload only with IT approval. WebExtension store is disabled.
extensions-ack-label = I accept sideload risk
extensions-apply = Save acknowledgment
extensions-status-idle = Policy list loaded; sideload ack pending
extensions-status-ready = Sideload acknowledgment saved
extensions-runtime-host-idle = Runtime host: sideload acknowledgment required
extensions-runtime-host-line =
    Runtime host ({ $id }): { $runtime } · local={ $storage } · sync={ $sync } · tab={ $tab } · action={ $action } · opts={ $options } · msg={ $message } · tabs={ $tabmsg } · cs={ $content }
osr-gpu-panel-summary = OSR → GPU
osr-gpu-panel-warning =
    Off-screen rendering chain: shared memory, dma-buf, WGPU bind, and CPU fallback.
osr-gpu-depth-idle = OSR depth: loading…
osr-gpu-depth-line =
    OSR depth: budget={ $budget }ms · transport={ $transport } · prod_gate={ $prod } · cpu={ $fallback } · gpu={ $gpu }
sdl-panel-summary = SDL (security lifecycle)
sdl-panel-warning =
    Cargo audit/deny, threat review stamp, bounty SLA, and weekly security CI.
sdl-depth-idle = SDL depth: loading…
sdl-depth-line =
    SDL depth: pillars={ $pillars } · audit={ $audit } · deny={ $deny } · threat={ $threat } · bounty={ $bounty } · prod={ $prod }
distribution-panel-summary = Distribution
distribution-panel-warning =
    Release channel, updater endpoint, and signed-release matrix (no secrets in verify).
distribution-depth-idle = Distribution depth: loading…
distribution-depth-line =
    Distribution depth: channel={ $channel } · compatible={ $compatible } · updater={ $updater } · prod={ $prod } · catalog={ $catalog }
lertiva-integration-panel-summary = Lertiva integration
lertiva-integration-panel-warning =
    Zip / Arc / Page schemes, Bearer auth, tenant header, and presign production gate.
lertiva-integration-depth-idle = Lertiva depth: loading…
lertiva-integration-depth-line =
    Lertiva depth: products={ $products } · zip={ $zip } · arc={ $arc } · page={ $page } · auth={ $auth } · prod={ $prod }
cef-engine-panel-summary = CEF engine
cef-engine-panel-warning =
    Chromium Embedded Framework: binary detection, subprocess model, and OSR production path.
cef-engine-depth-idle = CEF depth: loading…
cef-engine-depth-line =
    CEF depth: binary={ $present } · profiles={ $profiles } · active={ $profile } · paint={ $paint } · subprocess={ $subprocess }
sandbox-panel-summary = Sandbox
sandbox-panel-warning =
    Linux capability matrix and seccomp BPF; Windows/macOS are stub phases.
sandbox-depth-idle = Sandbox depth: loading…
sandbox-depth-line =
    Sandbox depth: matrix={ $matrix } · bpf={ $bpf } · profile={ $profile } · site={ $site } · phase={ $phase }
web-compat-panel-summary = Web compatibility
web-compat-panel-warning =
    Fixture catalog targets the CEF/Chromium engine; not a full WPT matrix.
web-compat-gate-status = Fixtures { $count } · production={ $ready }
web-compat-depth-idle = Web depth: loading…
web-compat-depth-line =
    Web depth: fixtures={ $fixtures } · categories={ $categories } · public={ $public } · features={ $features }
mobile-panel-summary = Mobile (v2)
mobile-v2-warning =
    Android/iOS MVP is not controlled from this desktop shell; parity table is informational.
mobile-gate-status = Parity { $ratio }% · ship={ $ready }
mobile-depth-idle = Mobile depth: loading…
mobile-depth-line =
    Mobile depth: gesture={ $gesture } · safe={ $safe } · share={ $share } · link={ $link } · scope={ $scope }%
sync-cloud-ack-label = I have read the cloud sync SSO stub warning
sync-cloud-enable-label = Cloud sync (opt-in)
sync-cloud-apply = Apply sync setting
sync-depth-idle = Sync depth: PWA acknowledgment pending
sync-depth-line =
    Depth: bookmarks={ $bookmarks } · bidirectional={ $bidirectional } · tabs={ $tabs } · cloud={ $cloud } · merge={ $merge }
sync-status-cloud-on = Cloud sync enabled (stub)
sync-status-cloud-off = Cloud sync off (local-first)
sync-auth-line = Auth stub: { $provider } · mode={ $local }
sync-local-first-active = Local-first: cloud sync off; SSO stub hidden.
devtools-panel-summary = DevTools
devtools-security-warning =
    Remote debugging should only be enabled on trusted networks. Off by default; recommended bind: 127.0.0.1.
devtools-ack-label = I have read the security warning
devtools-enable-label = Open inspector port
devtools-port-label = Inspector port
devtools-bind-line = Bind: { $host }:{ $port }
devtools-apply = Apply
devtools-health-btn = Health check
devtools-status-off = Off
devtools-status-on = On · { $url }
devtools-status-blocked = Bind blocked by policy
devtools-health-open = Inspector port is responding
devtools-health-pending = Configured (waiting for listener)
devtools-renderer-restarted = Renderer restarted (DevTools env)
devtools-depth-idle = CDP depth: loading…
devtools-depth-line =
    CDP depth: domains={ $domains } · targets={ $targets } · protocol={ $protocol } · net={ $network } · console={ $console } · cmd={ $cmd }
pwa-panel-summary = PWA / Sync
pwa-local-first-warning =
    Bookmarks stay on this device by default (local-first). Cloud sync requires a separate opt-in.
pwa-ack-label = I have read the PWA install notice
sync-profile-label = Profile id
pwa-install-btn = Install PWA
reading-export-btn = Export
reading-import-btn = Import
pwa-status-idle = Ready
pwa-status-installed = Service worker registered
pwa-status-export = Export OK ({ $count } items)
pwa-status-import = Import OK ({ $count } new)
