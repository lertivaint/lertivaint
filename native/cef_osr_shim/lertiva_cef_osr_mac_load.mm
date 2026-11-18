// macOS: load Chromium Embedded Framework at runtime (required; do not link libcef).
#import <Foundation/Foundation.h>

#include <string>
#include <sys/stat.h>

#include "include/wrapper/cef_library_loader.h"

#if defined(__has_include)
#if __has_include("include/cef_api_versions.h")
#include "include/cef_api_versions.h"
#elif __has_include("cef_api_versions.h")
#include "cef_api_versions.h"
#endif
#endif
#include "include/cef_api_hash.h"

#ifndef CEF_API_VERSION
#define CEF_API_VERSION 999999
#endif

static bool g_cef_library_loaded = false;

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
    if (cef_load_library(fw_binary.c_str()) != 1) {
        return 0;
    }
    cef_api_hash(CEF_API_VERSION, 0);
    g_cef_library_loaded = true;
    return 1;
}