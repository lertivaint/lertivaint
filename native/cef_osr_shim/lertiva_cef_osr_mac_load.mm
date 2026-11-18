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

static bool path_is_reg_file(const std::string& path) {
    struct stat st {};
    if (stat(path.c_str(), &st) != 0) {
        return false;
    }
    return S_ISREG(st.st_mode);
}

static std::string mac_framework_binary_candidates(const char* cef_root) {
    const std::string root(cef_root);
    const char* rels[] = {
        "/Frameworks/Chromium Embedded Framework.framework/Chromium Embedded Framework",
        "/Chromium Embedded Framework.framework/Chromium Embedded Framework",
        "/Release/Chromium Embedded Framework.framework/Chromium Embedded Framework",
    };
    for (const char* rel : rels) {
        const std::string path = root + rel;
        if (path_is_reg_file(path)) {
            return path;
        }
    }
    return {};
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
    const std::string fw_binary = mac_framework_binary_candidates(cef_root);
    if (fw_binary.empty()) {
        return 0;
    }
    // Load via dlopen — wrapper loader is not linked into this dylib.
    g_cef_framework_handle = dlopen(fw_binary.c_str(), RTLD_LAZY | RTLD_GLOBAL);
    if (g_cef_framework_handle == nullptr) {
        return 0;
    }
    mac_report_api_hash_after_load();
    g_cef_library_loaded = true;
    return 1;
}