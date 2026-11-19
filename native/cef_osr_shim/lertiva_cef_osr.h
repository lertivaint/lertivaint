#pragma once

#include <stdint.h>

typedef void (*lertiva_on_paint_t)(void* user, const uint8_t* bgra, int width, int height);

/// CEF `OnAcceleratedPaint` spike — Linux memfd with raw BGRA until real dma-buf export.
typedef void (*lertiva_on_accelerated_paint_t)(
    void* user,
    int dma_buf_fd,
    int width,
    int height,
    uint32_t drm_fourcc);

typedef struct {
    int32_t ok;
    char message[256];
} lertiva_cef_status_t;

#ifdef __cplusplus
extern "C" {
#endif

/// If this PID is a CEF subprocess, returns exit code >= 0; otherwise -1 (browser continues).
int lertiva_cef_osr_try_execute_subprocess(int argc, char** argv);

/// macOS AppKit bootstrap before `cef_initialize` (custom NSApplication subclass).
void lertiva_cef_osr_mac_bootstrap(void);

/// Log main bundle vs renderer bundle (MachPortRendezvous diagnostics).
void lertiva_cef_osr_mac_log_browser_bundle(void);

/// macOS runtime load of Chromium Embedded Framework + `cef_api_hash`.
int lertiva_cef_osr_mac_load_cef_library(const char* cef_root);

/// When `LERTIVAINT_CEF_ROOT` is unset, derive stage root from bundle/bin layout.
void lertiva_cef_osr_mac_ensure_cef_root_env(const char* argv0);

/// Initialize CEF in this process (browser). Requires unpacked Standard distribution.
lertiva_cef_status_t lertiva_cef_osr_init(const char* cef_root);

/// Browser init with subprocess helper path + real argc/argv (from `main`).
lertiva_cef_status_t lertiva_cef_osr_init2(
    const char* cef_root,
    const char* subprocess_path,
    int argc,
    char** argv);

/// Load `url`, invoke `on_paint` at least once before timeout (ms). Blocks the calling thread.
lertiva_cef_status_t lertiva_cef_osr_navigate(
    const char* url,
    lertiva_on_paint_t on_paint,
    void* user,
    int timeout_ms);

/// Optional accelerated callback (invoked on Linux when `LERTIVAINT_CEF_ACCELERATED_SHIM=1`).
lertiva_cef_status_t lertiva_cef_osr_navigate2(
    const char* url,
    lertiva_on_paint_t on_paint,
    lertiva_on_accelerated_paint_t on_accelerated,
    void* user,
    int timeout_ms);

void lertiva_cef_osr_do_message_loop_work(void);

/// Live shell viewport (DIP) + device scale; triggers `WasResized` when a browser exists.
void lertiva_cef_osr_set_view(int width, int height, float device_scale);

void lertiva_cef_osr_shutdown(void);

/// Last document title from CEF `OnTitleChange` after the most recent successful navigate (UTF-8).
const char* lertiva_cef_osr_last_document_title(void);

/// Re-deliver the last cached `OnPaint` buffer (no `load_url`). B3 live paint tick.
lertiva_cef_status_t lertiva_cef_osr_repaint_cached(
    lertiva_on_paint_t on_paint,
    lertiva_on_accelerated_paint_t on_accelerated,
    void* user);

/// OSR input: `kind` = pointer_down|pointer_up|pointer_move|wheel|key_down; coords 0..1000.
lertiva_cef_status_t lertiva_cef_osr_send_input(
    const char* kind,
    int x_permille,
    int y_permille,
    const char* key_utf8);

#ifdef __cplusplus
}
#endif
