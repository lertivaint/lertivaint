// macOS: load Chromium Embedded Framework at runtime (do not link libcef at build time).
#import <Foundation/Foundation.h>

#include <dlfcn.h>
#include <limits.h>
#include <stdlib.h>
#include <string>
#include <sys/stat.h>

#ifndef LERTIVA_CEF_API_VERSION
#define LERTIVA_CEF_API_VERSION 999999
#endif

#if defined(LERTIVA_CEF_HAVE_WRAPPER)
#include "include/cef_loader.h"
#endif

static bool g_cef_library_loaded = false;
static void* g_cef_framework_handle = nullptr;

static bool path_is_dir(const char* path) {
    struct stat st {};
    if (path == nullptr || stat(path, &st) != 0) {
        return false;
    }
    return S_ISDIR(st.st_mode);
}

static std::string mac_realpath_dir(const std::string& path) {
    char resolved[PATH_MAX]{};
    if (realpath(path.c_str(), resolved) != nullptr) {
        return std::string(resolved);
    }
    return path;
}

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

static std::string mac_embedded_framework_bundle(const std::string& root) {
    if (const char* main_bundle = std::getenv("LERTIVAINT_CEF_MAIN_BUNDLE_PATH")) {
        if (main_bundle[0] != '\0') {
            const std::string embedded = std::string(main_bundle) +
                                         "/Contents/Frameworks/Chromium Embedded Framework.framework";
            if (path_is_dir(embedded.c_str())) {
                return mac_realpath_dir(embedded);
            }
        }
    }
    return {};
}

static std::string mac_stage_framework_bundle(const std::string& root) {
    const char* rels[] = {
        "/Frameworks/Chromium Embedded Framework.framework",
        "/Chromium Embedded Framework.framework",
        "/Release/Chromium Embedded Framework.framework",
    };
    for (const char* rel : rels) {
        const std::string candidate = root + rel;
        if (path_is_dir(candidate.c_str())) {
            return mac_realpath_dir(candidate);
        }
    }
    return {};
}

static std::string mac_pick_framework_bundle_path(const std::string& root) {
    const std::string embedded = mac_embedded_framework_bundle(root);
    if (!embedded.empty()) {
        return embedded;
    }
    return mac_stage_framework_bundle(root);
}

#if !defined(LERTIVA_CEF_HAVE_WRAPPER)
static bool mac_dlopen_cef_framework_bundle(const std::string& fw_bundle_path) {
    if (!path_is_dir(fw_bundle_path.c_str())) {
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
        g_cef_framework_handle =
            dlopen([exec_path fileSystemRepresentation], RTLD_LAZY | RTLD_FIRST);
        return g_cef_framework_handle != nullptr;
    }
}
#endif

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
    if (std::getenv("LERTIVAINT_CEF_MAIN_BUNDLE_PATH") != nullptr) {
        mac_preload_host_bundle_from_env();
    }
    const std::string fw_bundle = mac_pick_framework_bundle_path(root);
    if (fw_bundle.empty()) {
        return 0;
    }
#if defined(LERTIVA_CEF_HAVE_WRAPPER)
    if (cef_load_library(fw_bundle.c_str()) == 0) {
        return 0;
    }
#else
    if (!mac_dlopen_cef_framework_bundle(fw_bundle)) {
        return 0;
    }
#endif
    mac_report_api_hash_after_load();
    g_cef_library_loaded = true;
    return 1;
}