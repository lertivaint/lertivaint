// CEF browser subprocess entry (spawned via CefSettings.browser_subprocess_path).
#include <cstdio>
#include <cstdlib>

#include "lertiva_cef_capi.h"
#include "lertiva_cef_osr.h"

#include "lertiva_cef_osr_app.h"

int main(int argc, char* argv[]) {
#if defined(__APPLE__)
    // Browser-only: Renderer.app bundle for ICU. Helpers must not dlopen the Renderer .app.
    unsetenv("LERTIVAINT_CEF_MAIN_BUNDLE_PATH");
    if (argc > 0 && argv != nullptr && argv[0] != nullptr) {
        lertiva_cef_osr_mac_ensure_cef_root_env(argv[0]);
    }
    const char* cef_root = std::getenv("LERTIVAINT_CEF_ROOT");
    if (cef_root == nullptr || cef_root[0] == '\0' ||
        lertiva_cef_osr_mac_load_cef_library(cef_root) != 1) {
        fprintf(
            stderr,
            "[lertiva_cef_osr] helper cef_load_library failed (LERTIVAINT_CEF_ROOT=%s)\n",
            cef_root ? cef_root : "(null)");
        fflush(stderr);
        return 1;
    }
    lertiva_cef_osr_mac_bootstrap();
#endif
    cef_main_args_t main_args{};
    main_args.argc = argc;
    main_args.argv = argv;
    const int code = cef_execute_process(&main_args, lertiva_cef_osr_app(), nullptr);
    if (code >= 0) {
        return code;
    }
    return 1;
}
