// CEF ≥132 ships split headers under include/capi/ (no monolithic include/cef_capi.h).
#ifndef LERTIVA_CEF_CAPI_H
#define LERTIVA_CEF_CAPI_H

#if defined(__has_include)
#if __has_include("include/cef_capi.h")
#include "include/cef_capi.h"
#define LERTIVA_CEF_CAPI_LEGACY 1
#endif
#endif

#ifndef LERTIVA_CEF_CAPI_LEGACY
#include "include/capi/cef_app_capi.h"
#include "include/capi/cef_browser_capi.h"
#include "include/capi/cef_client_capi.h"
#include "include/capi/cef_display_handler_capi.h"
#include "include/capi/cef_frame_capi.h"
#include "include/capi/cef_load_handler_capi.h"
#include "include/capi/cef_render_handler_capi.h"
#include "include/internal/cef_string.h"
#include "include/internal/cef_types.h"
#endif

#endif