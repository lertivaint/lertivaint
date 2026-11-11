// CEF browser subprocess entry (spawned via CefSettings.browser_subprocess_path).
#include "include/cef_capi.h"

int main(int argc, char* argv[]) {
    cef_main_args_t main_args{};
    main_args.argc = argc;
    main_args.argv = argv;
    const int code = cef_execute_process(&main_args, nullptr, nullptr);
    if (code >= 0) {
        return code;
    }
    return 1;
}
