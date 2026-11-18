// macOS: load Chromium Embedded Framework at runtime (do not link libcef at build time).
#import <Foundation/Foundation.h>

#include <dlfcn.h>
#include <string>
#include <sys/stat.h>

#ifndef LERTIVA_CEF_API_VERSION
#define LERTIVA_CEF_API_VERSION 999999
#endif

static bool g_cef_library_loaded = false;
static void* g_cef_framework_handle = nullptr;

static void mac_preload_bundle_path(const char* bundle_path) {
    if (bundle_path == nullptr || bundle_path[0] == '\0') {
        return;
    }
    @autoreleasepool {
        NSString* path = [NSString stringWithUTF8String:bundle_path];
        NSBundle* bundle = [NSBundle bundleWithPath:path];
        if (bundle != nil) {
            (void)[bundle load];
        }
    }
}

static void mac_preload_host_bundle_from_env(void) {
    mac_preload_bundle_path(std::getenv("LERTIVAINT_CEF_MAIN_BUNDLE_PATH"));
}

static bool mac_dlopen_cef_framework_bundle(const std::string& fw_bundle_path) {
    struct stat st {};
    if (stat(fw_bundle_path.c_str(), &st) != 0 || !S_ISDIR(st.st_mode)) {
        return false;
    }
    @autoreleasepool {
        NSString* path = [NSString stringWithUTF8String:fw_bundle_path.c_str()];
        NSBundle* bundle = [NSBundle bundleWithPath:path];
        if (bundle == nil) {
            return false;
        }
        if (![bundle load]) {
            return false;
        }
        NSString* exec_path = [bundle executablePath];
        if (exec_path == nil || exec_path.length == 0U) {
            return false;
        }
        // CEF redistrib: dlopen via bundle executablePath (ICU reads framework NSBundle).
        g_cef_framework_handle =
            dlopen([exec_path fileSystemRepresentation], RTLD_LAZY | RTLD_FIRST);
        return g_cef_framework_handle != nullptr;
    }
}

static bool mac_load_cef_framework_bundle(const std::string& root) {
    const char* bundle_rels[] = {
        "/Frameworks/Chromium Embedded Framework.framework",
        "/Chromium Embedded Framework.framework",
        "/Release/Chromium Embedded Framework.framework",
    };
    for (const char* rel : bundle_rels) {
        const std::string fw_bundle = root + rel;
        if (mac_dlopen_cef_framework_bundle(fw_bundle)) {
            return true;
        }
    }
    return false;
}

static void mac_report_api_hash_after_load(void) {
    typedef const char* (*cef_api_hash_fn)(int, int);
    void* sym = dlsym(RTLD_DEFAULT, "cef_api_hash");
    if (sym == nullptr) {
        return;
    }
    auto hash = reinterpret_cast<cef_api_hash_fn>(sym);
    (void)hash(LERTIVA_CEF_API_VERSION, 0);
}

extern "C" int lertiva_cef_osr_mac_load_cef_library(const char* cef_root) {
    if (g_cef_library_loaded) {
        return 1;
    }
    if (cef_root == nullptr || cef_root[0] == '\0') {
        return 0;
    }
    const std::string root(cef_root);
    mac_preload_host_bundle_from_env();
    if (!mac_load_cef_framework_bundle(root)) {
        return 0;
    }
    mac_report_api_hash_after_load();
    g_cef_library_loaded = true;
    return 1;
}