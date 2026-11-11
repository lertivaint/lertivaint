#pragma once

#include <stdint.h>

typedef void (*lertiva_on_paint_t)(void* user, const uint8_t* bgra, int width, int height);

typedef struct {
    int32_t ok;
    char message[256];
} lertiva_cef_status_t;

#ifdef __cplusplus
extern "C" {
#endif

/// Initialize CEF in this process (browser). Requires unpacked Standard distribution.
lertiva_cef_status_t lertiva_cef_osr_init(const char* cef_root);

/// Load `url`, invoke `on_paint` at least once before timeout (ms). Blocks the calling thread.
lertiva_cef_status_t lertiva_cef_osr_navigate(
    const char* url,
    lertiva_on_paint_t on_paint,
    void* user,
    int timeout_ms);

void lertiva_cef_osr_do_message_loop_work(void);

void lertiva_cef_osr_shutdown(void);

#ifdef __cplusplus
}
#endif
