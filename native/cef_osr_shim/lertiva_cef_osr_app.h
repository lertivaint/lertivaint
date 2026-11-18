#pragma once

struct _cef_app_t;

#ifdef __cplusplus
extern "C" {
#endif

/// Minimal CefApp: shared GPU/command-line policy for browser + subprocesses.
struct _cef_app_t* lertiva_cef_osr_app(void);

#ifdef __cplusplus
}
#endif