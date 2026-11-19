// macOS: load Chromium Embedded Framework at runtime (do not link libcef at build time).
#import <Foundation/Foundation.h>

#include <cstdio>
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

static std::string mac_derive_stage_root_from_executable(const char* argv0) {
    if (argv0 == nullptr || argv0[0] == '\0') {
        return {};
    }
    const std::string path(argv0);
    const std::string app_marker = ".app/Contents/MacOS/";
    const auto app_pos = path.rfind(app_marker);
    if (app_pos != std::string::npos) {
        const std::string bundle_path = path.substr(0, app_pos + 4U);
        const auto fw_pos = bundle_path.rfind("/Frameworks/");
        if (fw_pos != std::string::npos) {
            return path.substr(0, fw_pos);
        }
    }
    const std::string bin_marker = "/bin/";
    const auto bin_pos = path.rfind(bin_marker);
    if (bin_pos != std::string::npos) {
        return path.substr(0, bin_pos);
    }
    return {};
}

extern "C" void lertiva_cef_osr_mac_ensure_cef_root_env(const char* argv0) {
    const char* existing = std::getenv("LERTIVAINT_CEF_ROOT");
    if (existing != nullptr && existing[0] != '\0') {
        return;
    }
    const std::string derived = mac_derive_stage_root_from_executable(argv0);
    if (derived.empty()) {
        return;
    }
    ::setenv("LERTIVAINT_CEF_ROOT", derived.c_str(), 1);
    fprintf(stderr, "[lertiva_cef_osr] derived LERTIVAINT_CEF_ROOT=%s\n", derived.c_str());
    fflush(stderr);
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