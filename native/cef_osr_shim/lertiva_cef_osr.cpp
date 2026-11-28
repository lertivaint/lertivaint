#include "lertiva_cef_osr.h"
#include "lertiva_cef_osr_app.h"

#if defined(__APPLE__)
extern "C" void lertiva_cef_osr_mac_bootstrap(void);
extern "C" void lertiva_cef_osr_mac_log_browser_bundle(void);
extern "C" int lertiva_cef_osr_mac_load_cef_library(const char* cef_root);
#endif

#include <atomic>
#include <chrono>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <string>
#include <thread>
#include <vector>

#if defined(__APPLE__) || !defined(_WIN32)
#include <sys/stat.h>
#endif

#if defined(__linux__)
#include <fcntl.h>
#include <sys/mman.h>
#include <sys/syscall.h>
#include <unistd.h>
#ifndef MFD_CLOEXEC
#define MFD_CLOEXEC 0x0001U
#endif
#ifndef SYS_memfd_create
#ifdef __NR_memfd_create
#define SYS_memfd_create __NR_memfd_create
#endif
#endif
#endif

#include "lertiva_cef_capi.h"
#include "include/capi/cef_life_span_handler_capi.h"

namespace {

constexpr int kRefCount = 1;
int g_osr_view_w = 1280;
int g_osr_view_h = 720;
float g_osr_device_scale = 1.0f;

static int clamp_osr_dim(int value, int lo, int hi) {
    if (value < lo) {
        return lo;
    }
    if (value > hi) {
        return hi;
    }
    return value;
}

static void refresh_osr_view_from_env() {
    if (const char* w = std::getenv("LERTIVAINT_OSR_VIEW_WIDTH")) {
        if (w[0] != '\0') {
            g_osr_view_w = clamp_osr_dim(std::atoi(w), 640, 2560);
        }
    }
    if (const char* h = std::getenv("LERTIVAINT_OSR_VIEW_HEIGHT")) {
        if (h[0] != '\0') {
            g_osr_view_h = clamp_osr_dim(std::atoi(h), 480, 1600);
        }
    }
    float scale = 1.0f;
#if defined(__APPLE__)
    scale = 2.0f;
#endif
    if (const char* s = std::getenv("LERTIVAINT_OSR_DEVICE_SCALE")) {
        if (s[0] != '\0') {
            scale = static_cast<float>(std::atof(s));
        }
    }
    if (scale < 1.0f) {
        scale = 1.0f;
    }
    if (scale > 3.0f) {
        scale = 3.0f;
    }
    g_osr_device_scale = scale;
}

void CEF_CALLBACK dummy_add_ref(cef_base_ref_counted_t* self) {
    (void)self;
}

int CEF_CALLBACK dummy_release(cef_base_ref_counted_t* self) {
    (void)self;
    return kRefCount;
}

int CEF_CALLBACK dummy_has_one_ref(cef_base_ref_counted_t* self) {
    (void)self;
    return 1;
}

int CEF_CALLBACK dummy_has_at_least_one_ref(cef_base_ref_counted_t* self) {
    (void)self;
    return 1;
}

std::atomic<bool> g_initialized{false};
lertiva_on_paint_t g_paint_cb = nullptr;
lertiva_on_accelerated_paint_t g_accel_cb = nullptr;
void* g_paint_user = nullptr;
std::atomic<bool> g_got_paint{false};
std::atomic<bool> g_browser_created{false};
cef_browser_t* g_browser = nullptr;
char g_last_document_title[512]{};
std::vector<uint8_t> g_last_bgra;
int g_last_frame_w = 0;
int g_last_frame_h = 0;

void clear_last_document_title() { g_last_document_title[0] = '\0'; }

void set_last_document_title(const cef_string_t* title) {
    if (title == nullptr) {
        clear_last_document_title();
        return;
    }
    cef_string_utf8_t utf8{};
    if (title->str == nullptr ||
        cef_string_utf16_to_utf8(title->str, title->length, &utf8) != 1) {
        clear_last_document_title();
        return;
    }
    std::strncpy(g_last_document_title, utf8.str, sizeof(g_last_document_title) - 1);
    g_last_document_title[sizeof(g_last_document_title) - 1] = '\0';
    cef_string_utf8_clear(&utf8);
}

void CEF_CALLBACK on_paint(struct _cef_render_handler_t* self,
                           struct _cef_browser_t* browser,
                           cef_paint_element_type_t type,
                           size_t dirtyRectsCount,
                           cef_rect_t const* dirtyRects,
                           const void* buffer,
                           int width,
                           int height) {
    (void)self;
    (void)browser;
    (void)dirtyRectsCount;
    (void)dirtyRects;
    if (type != PET_VIEW || buffer == nullptr || width <= 0 || height <= 0) {
        return;
    }
    const size_t nbytes = static_cast<size_t>(width) * static_cast<size_t>(height) * 4u;
    if (nbytes > 0) {
        g_last_bgra.resize(nbytes);
        std::memcpy(g_last_bgra.data(), buffer, nbytes);
        g_last_frame_w = width;
        g_last_frame_h = height;
    }
    // Deliver g_paint_cb only on the navigate thread after the pump loop. Calling Rust
    // from CEF's render IO thread crashed bundled Renderer on macOS Big Sur.
#if defined(__linux__)
    if (g_accel_cb != nullptr) {
        const char* env = std::getenv("LERTIVAINT_CEF_ACCELERATED_SHIM");
        if (env != nullptr && env[0] == '1') {
            const size_t byte_len = static_cast<size_t>(width) * static_cast<size_t>(height) * 4u;
            int memfd = static_cast<int>(::syscall(SYS_memfd_create, "lertiva-cef-accel", MFD_CLOEXEC));
            if (memfd >= 0) {
                if (::ftruncate(memfd, static_cast<off_t>(byte_len)) == 0) {
                    void* map = ::mmap(nullptr, byte_len, PROT_READ | PROT_WRITE, MAP_SHARED, memfd, 0);
                    if (map != MAP_FAILED) {
                        std::memcpy(map, buffer, byte_len);
                        ::munmap(map, byte_len);
                        constexpr uint32_t kFourccAbgr8888 = 0x34325241u; // DRM_FORMAT_ABGR8888
                        g_accel_cb(g_paint_user, memfd, width, height, kFourccAbgr8888);
                        ::close(memfd);
                    } else {
                        ::close(memfd);
                    }
                } else {
                    ::close(memfd);
                }
            }
        }
    }
#endif
    g_got_paint.store(true, std::memory_order_release);
}

void CEF_CALLBACK get_view_rect(struct _cef_render_handler_t* self,
                                struct _cef_browser_t* browser,
                                cef_rect_t* rect) {
    (void)self;
    (void)browser;
    if (rect == nullptr) {
        return;
    }
    rect->x = 0;
    rect->y = 0;
    rect->width = g_osr_view_w;
    rect->height = g_osr_view_h;
}

int CEF_CALLBACK get_screen_info(struct _cef_render_handler_t* self,
                                 struct _cef_browser_t* browser,
                                 cef_screen_info_t* screen_info) {
    (void)self;
    (void)browser;
    if (screen_info == nullptr) {
        return 0;
    }
    screen_info->device_scale_factor = g_osr_device_scale;
    screen_info->depth = 24;
    screen_info->depth_per_component = 8;
    screen_info->is_monochrome = 0;
    screen_info->rect.x = 0;
    screen_info->rect.y = 0;
    screen_info->rect.width = g_osr_view_w;
    screen_info->rect.height = g_osr_view_h;
    screen_info->available_rect = screen_info->rect;
    return 1;
}

struct _cef_render_handler_t* CEF_CALLBACK get_render_handler(
    struct _cef_client_t* self) {
    (void)self;
    static cef_render_handler_t handler{};
    if (handler.base.size == 0) {
        handler.base.size = sizeof(cef_render_handler_t);
        handler.base.add_ref = dummy_add_ref;
        handler.base.release = dummy_release;
        handler.base.has_one_ref = dummy_has_one_ref;
        handler.base.has_at_least_one_ref = dummy_has_at_least_one_ref;
        handler.get_view_rect = get_view_rect;
        handler.get_screen_info = get_screen_info;
        handler.on_paint = on_paint;
    }
    return &handler;
}

void CEF_CALLBACK on_title_change(struct _cef_display_handler_t* self,
                                  struct _cef_browser_t* browser,
                                  const cef_string_t* title) {
    (void)self;
    (void)browser;
    set_last_document_title(title);
}

void CEF_CALLBACK on_after_created(struct _cef_life_span_handler_t* self,
                                   struct _cef_browser_t* browser) {
    (void)self;
    g_browser = browser;
    g_browser_created.store(true, std::memory_order_release);
#if defined(__APPLE__)
    fprintf(stderr,
            "[lertiva_cef_osr] browser_created ok view=%dx%d\n",
            g_osr_view_w,
            g_osr_view_h);
    fflush(stderr);
#endif
    if (browser != nullptr) {
        cef_browser_host_t* host = browser->get_host(browser);
        if (host != nullptr && host->was_resized != nullptr) {
            host->was_resized(host);
        }
    }
}

void CEF_CALLBACK on_loading_state_change(struct _cef_load_handler_t* self,
                                            struct _cef_browser_t* browser,
                                            int is_loading,
                                            int can_go_back,
                                            int can_go_forward) {
    (void)self;
    (void)browser;
    (void)can_go_back;
    (void)can_go_forward;
#if defined(__APPLE__)
    fprintf(stderr,
            "[lertiva_cef_osr] loading_state is_loading=%d\n",
            is_loading);
    fflush(stderr);
#endif
}

void CEF_CALLBACK on_load_error(struct _cef_load_handler_t* self,
                                struct _cef_browser_t* browser,
                                struct _cef_frame_t* frame,
                                cef_errorcode_t error_code,
                                const cef_string_t* error_text,
                                const cef_string_t* failed_url) {
    (void)self;
    (void)browser;
    (void)frame;
#if defined(__APPLE__)
    cef_string_utf8_t url_utf8{};
    cef_string_utf8_t err_utf8{};
    const char* url = "?";
    const char* err = "?";
    if (failed_url != nullptr &&
        cef_string_utf16_to_utf8(failed_url->str, failed_url->length, &url_utf8) == 1) {
        url = url_utf8.str;
    }
    if (error_text != nullptr &&
        cef_string_utf16_to_utf8(error_text->str, error_text->length, &err_utf8) == 1) {
        err = err_utf8.str;
    }
    fprintf(stderr,
            "[lertiva_cef_osr] load_error code=%d url=%s msg=%s\n",
            static_cast<int>(error_code),
            url,
            err);
    fflush(stderr);
    cef_string_utf8_clear(&url_utf8);
    cef_string_utf8_clear(&err_utf8);
#endif
}

struct _cef_load_handler_t* CEF_CALLBACK get_load_handler(struct _cef_client_t* self) {
    (void)self;
    static cef_load_handler_t handler{};
    if (handler.base.size == 0) {
        handler.base.size = sizeof(cef_load_handler_t);
        handler.base.add_ref = dummy_add_ref;
        handler.base.release = dummy_release;
        handler.base.has_one_ref = dummy_has_one_ref;
        handler.base.has_at_least_one_ref = dummy_has_at_least_one_ref;
        handler.on_loading_state_change = on_loading_state_change;
        handler.on_load_error = on_load_error;
    }
    return &handler;
}

struct _cef_life_span_handler_t* CEF_CALLBACK get_life_span_handler(
    struct _cef_client_t* self) {
    (void)self;
    static cef_life_span_handler_t handler{};
    if (handler.base.size == 0) {
        handler.base.size = sizeof(cef_life_span_handler_t);
        handler.base.add_ref = dummy_add_ref;
        handler.base.release = dummy_release;
        handler.base.has_one_ref = dummy_has_one_ref;
        handler.base.has_at_least_one_ref = dummy_has_at_least_one_ref;
        handler.on_after_created = on_after_created;
    }
    return &handler;
}

struct _cef_display_handler_t* CEF_CALLBACK get_display_handler(
    struct _cef_client_t* self) {
    (void)self;
    static cef_display_handler_t handler{};
    if (handler.base.size == 0) {
        handler.base.size = sizeof(cef_display_handler_t);
        handler.base.add_ref = dummy_add_ref;
        handler.base.release = dummy_release;
        handler.base.has_one_ref = dummy_has_one_ref;
        handler.base.has_at_least_one_ref = dummy_has_at_least_one_ref;
        handler.on_title_change = on_title_change;
    }
    return &handler;
}

cef_client_t g_client{};

cef_client_t* client_instance() {
    if (g_client.base.size == 0) {
        g_client.base.size = sizeof(cef_client_t);
        g_client.base.add_ref = dummy_add_ref;
        g_client.base.release = dummy_release;
        g_client.base.has_one_ref = dummy_has_one_ref;
        g_client.base.has_at_least_one_ref = dummy_has_at_least_one_ref;
        g_client.get_render_handler = get_render_handler;
        g_client.get_display_handler = get_display_handler;
        g_client.get_life_span_handler = get_life_span_handler;
        g_client.get_load_handler = get_load_handler;
    }
    return &g_client;
}

lertiva_cef_status_t fail(const char* msg) {
    lertiva_cef_status_t st{};
    st.ok = 0;
    std::strncpy(st.message, msg, sizeof(st.message) - 1);
    return st;
}

lertiva_cef_status_t ok_status() {
    lertiva_cef_status_t st{};
    st.ok = 1;
    std::strncpy(st.message, "ok", sizeof(st.message));
    return st;
}

bool set_cef_string_utf8(const char* src, cef_string_t* out) {
    if (src == nullptr || out == nullptr) {
        return false;
    }
    const size_t len = std::strlen(src);
    return cef_string_from_utf8(src, len, out) == 1;
}

#if defined(__APPLE__)
bool path_is_reg_file(const char* path) {
    struct stat st {};
    if (path == nullptr || stat(path, &st) != 0) {
        return false;
    }
    return S_ISREG(st.st_mode);
}

bool path_is_dir(const char* path) {
    struct stat st {};
    if (path == nullptr || stat(path, &st) != 0) {
        return false;
    }
    return S_ISDIR(st.st_mode);
}

std::string mac_cef_resources_dir(const std::string& root) {
    const char* rels[] = {
        "/Frameworks/Chromium Embedded Framework.framework/Resources",
        "/Resources",
    };
    for (const char* rel : rels) {
        const std::string dir = root + rel;
        if (!path_is_dir(dir.c_str())) {
            continue;
        }
        if (path_is_reg_file((dir + "/icudtl.dat").c_str())) {
            return dir;
        }
    }
    return root + "/Resources";
}
#endif

#if defined(__APPLE__)
void mac_apply_main_bundle_from_argv(int argc, char** argv, cef_settings_t* settings) {
    if (settings == nullptr || argc < 1 || argv == nullptr || argv[0] == nullptr) {
        return;
    }
    if (settings->main_bundle_path.length > 0) {
        return;
    }
    const std::string exec_path(argv[0]);
    const std::string needle = ".app/Contents/MacOS/";
    const auto pos = exec_path.find(needle);
    if (pos == std::string::npos) {
        return;
    }
    const std::string bundle = exec_path.substr(0, pos + 4U);
    const std::string icu = bundle + "/Contents/Resources/icudtl.dat";
    if (path_is_reg_file(icu.c_str())) {
        set_cef_string_utf8(bundle.c_str(), &settings->main_bundle_path);
    }
}
#endif

bool diagnose_mode_enabled() {
    const char* e = std::getenv("LERTIVAINT_CEF_DIAGNOSE");
    if (e == nullptr || e[0] == '\0') {
        return false;
    }
    return e[0] == '1' || e[0] == 'y' || e[0] == 'Y' || e[0] == 't' || e[0] == 'T';
}

void apply_diagnose_log_settings(cef_settings_t* settings) {
    if (settings == nullptr || !diagnose_mode_enabled()) {
        return;
    }
    settings->log_severity = LOGSEVERITY_INFO;
    std::string log_path;
    if (const char* env_log = std::getenv("LERTIVAINT_CEF_LOG")) {
        if (env_log[0] != '\0') {
            log_path = env_log;
        }
    }
    if (log_path.empty()) {
        if (const char* tmp = std::getenv("TMPDIR")) {
            log_path = std::string(tmp) + "/lertivaint-cef-chromium.log";
        } else {
            log_path = "/tmp/lertivaint-cef-chromium.log";
        }
    }
    set_cef_string_utf8(log_path.c_str(), &settings->log_file);
#if defined(__APPLE__)
    fprintf(stderr, "[lertiva_cef_osr] diagnose log_file=%s\n", log_path.c_str());
    fflush(stderr);
#endif
}

void configure_settings_paths(cef_settings_t* settings, const char* cef_root) {
    std::string root(cef_root);
#if defined(__APPLE__)
    const std::string resources = mac_cef_resources_dir(root);
#else
    std::string resources = root + "/Resources";
#endif
    std::string locales = resources + "/locales";
#if defined(__APPLE__)
    const std::string stage_locales = root + "/Resources/locales";
    if (path_is_dir(stage_locales.c_str())) {
        locales = stage_locales;
    } else if (!path_is_dir(locales.c_str())) {
        locales = resources;
    }
#endif
    set_cef_string_utf8(resources.c_str(), &settings->resources_dir_path);
    set_cef_string_utf8(locales.c_str(), &settings->locales_dir_path);
    std::string cache_root;
    if (const char* user_data = std::getenv("LERTIVAINT_CEF_USER_DATA")) {
        if (user_data[0] != '\0') {
            cache_root = user_data;
        }
    }
    if (cache_root.empty()) {
        if (const char* home = std::getenv("HOME")) {
            cache_root = std::string(home) + "/Library/Application Support/lertivaint/cef";
        } else {
            cache_root = root + "/.cef-user-data";
        }
    }
#if !defined(_WIN32)
    for (std::size_t i = 0; i < cache_root.size(); ++i) {
        if (cache_root[i] == '/' && i > 0) {
            const std::string partial = cache_root.substr(0, i);
            (void)mkdir(partial.c_str(), 0755);
        }
    }
    (void)mkdir(cache_root.c_str(), 0755);
#endif
    set_cef_string_utf8(cache_root.c_str(), &settings->root_cache_path);
    const std::string profile_cache = cache_root + "/Default";
#if !defined(_WIN32)
    (void)mkdir(profile_cache.c_str(), 0755);
#endif
    set_cef_string_utf8(profile_cache.c_str(), &settings->cache_path);
#if defined(__APPLE__)
    // CefSettings.framework_dir_path: canonical stage Framework copy (not Renderer.app symlink).
    const char* fw_name = "Chromium Embedded Framework.framework";
    std::string fw_bundle;
    const std::string stage_bundle = root + "/Frameworks/" + fw_name;
    if (path_is_dir(stage_bundle.c_str())) {
        fw_bundle = stage_bundle;
    } else if (const char* main_bundle = std::getenv("LERTIVAINT_CEF_MAIN_BUNDLE_PATH")) {
        if (main_bundle[0] != '\0') {
            const std::string embedded =
                std::string(main_bundle) + "/Contents/Frameworks/" + fw_name;
            if (path_is_dir(embedded.c_str())) {
                fw_bundle = embedded;
            }
        }
    }
    if (fw_bundle.empty()) {
        if (path_is_dir((root + "/" + fw_name).c_str())) {
            fw_bundle = root + "/" + fw_name;
        } else {
            fw_bundle = stage_bundle;
        }
    }
    set_cef_string_utf8(fw_bundle.c_str(), &settings->framework_dir_path);
    // Renderer child: never point main_bundle_path at Explorer.app (no icudtl.dat there).
    if (const char* bundle = std::getenv("LERTIVAINT_CEF_MAIN_BUNDLE_PATH")) {
        if (bundle[0] != '\0') {
            const std::string icu = std::string(bundle) + "/Contents/Resources/icudtl.dat";
            if (path_is_reg_file(icu.c_str())) {
                set_cef_string_utf8(bundle, &settings->main_bundle_path);
            }
        }
    }
#endif
}

#if defined(__APPLE__)
static void mac_log_utf8_setting(const char* label, const cef_string_t* value) {
    if (label == nullptr || value == nullptr || value->length == 0) {
        fprintf(stderr, "[lertiva_cef_osr] %s=(empty)\n", label ? label : "setting");
        return;
    }
    cef_string_utf8_t utf8{};
    if (cef_string_utf16_to_utf8(value->str, value->length, &utf8) == 1 && utf8.str != nullptr) {
        fprintf(stderr, "[lertiva_cef_osr] %s=%s\n", label, utf8.str);
        cef_string_utf8_clear(&utf8);
    } else {
        fprintf(stderr, "[lertiva_cef_osr] %s=(encode failed)\n", label);
    }
}

static void mac_log_init_settings(const cef_settings_t* settings, int argc, char** argv) {
    if (settings == nullptr) {
        return;
    }
    fprintf(stderr, "[lertiva_cef_osr] cef_initialize settings dump:\n");
    if (argc > 0 && argv != nullptr && argv[0] != nullptr) {
        fprintf(stderr, "[lertiva_cef_osr] argv0=%s\n", argv[0]);
    }
    mac_log_utf8_setting("framework_dir_path", &settings->framework_dir_path);
    mac_log_utf8_setting("main_bundle_path", &settings->main_bundle_path);
    mac_log_utf8_setting("browser_subprocess_path", &settings->browser_subprocess_path);
    mac_log_utf8_setting("resources_dir_path", &settings->resources_dir_path);
    mac_log_utf8_setting("locales_dir_path", &settings->locales_dir_path);
    mac_log_utf8_setting("root_cache_path", &settings->root_cache_path);
    mac_log_utf8_setting("cache_path", &settings->cache_path);
    fprintf(stderr,
            "[lertiva_cef_osr] multi_threaded_message_loop=%d external_message_pump=%d\n",
            settings->multi_threaded_message_loop,
            settings->external_message_pump);
    fflush(stderr);
}
#endif

bool browser_should_skip_execute_process(const char* subprocess_path, int argc, char** argv) {
    if (const char* e = std::getenv("LERTIVAINT_CEF_BROWSER_SKIP_EXECUTE")) {
        if (e[0] == '1' || e[0] == 'y' || e[0] == 'Y' || e[0] == 't' || e[0] == 'T') {
            return true;
        }
    }
    if (subprocess_path == nullptr || subprocess_path[0] == '\0') {
        return false;
    }
    if (argc < 1 || argv == nullptr || argv[0] == nullptr) {
        return true;
    }
    std::string helper(subprocess_path);
    std::string self(argv[0]);
    if (helper != self) {
        return true;
    }
    return false;
}

void set_subprocess_path(cef_settings_t* settings, const char* subprocess_path) {
    const char* path = subprocess_path;
    if (path == nullptr || path[0] == '\0') {
        path = std::getenv("LERTIVAINT_CEF_SUBPROCESS_PATH");
    }
    if (path != nullptr && path[0] != '\0') {
        set_cef_string_utf8(path, &settings->browser_subprocess_path);
    }
}

} // namespace

extern "C" int lertiva_cef_osr_try_execute_subprocess(int argc, char** argv) {
#if defined(__APPLE__)
    if (argc > 0 && argv != nullptr && argv[0] != nullptr) {
        lertiva_cef_osr_mac_ensure_cef_root_env(argv[0]);
    }
    const char* cef_root = std::getenv("LERTIVAINT_CEF_ROOT");
    if (cef_root == nullptr || cef_root[0] == '\0') {
        return -1;
    }
    if (lertiva_cef_osr_mac_load_cef_library(cef_root) != 1) {
        return -1;
    }
    lertiva_cef_osr_mac_bootstrap();
#endif
    cef_main_args_t main_args{};
    main_args.argc = argc;
    main_args.argv = argv;
    return cef_execute_process(&main_args, lertiva_cef_osr_app(), nullptr);
}

extern "C" lertiva_cef_status_t lertiva_cef_osr_init(const char* cef_root) {
    return lertiva_cef_osr_init2(cef_root, nullptr, 0, nullptr);
}

extern "C" lertiva_cef_status_t lertiva_cef_osr_init2(
    const char* cef_root,
    const char* subprocess_path,
    int argc,
    char** argv) {
    if (g_initialized.load()) {
        return ok_status();
    }
    refresh_osr_view_from_env();

#if defined(__APPLE__)
    if (argc > 0 && argv != nullptr && argv[0] != nullptr) {
        lertiva_cef_osr_mac_ensure_cef_root_env(argv[0]);
    }
#endif
    if (cef_root == nullptr || cef_root[0] == '\0') {
        cef_root = std::getenv("LERTIVAINT_CEF_ROOT");
    }
    if (cef_root == nullptr || cef_root[0] == '\0') {
        return fail("missing cef_root");
    }

#if defined(__APPLE__)
    if (lertiva_cef_osr_mac_load_cef_library(cef_root) != 1) {
        return fail("cef_load_library failed (set LERTIVAINT_CEF_ROOT)");
    }
#endif

    cef_main_args_t main_args{};
    main_args.argc = argc;
    main_args.argv = argv;

    cef_settings_t settings{};
    settings.size = sizeof(settings);
    settings.no_sandbox = 1;
    settings.windowless_rendering_enabled = 1;
#if defined(__APPLE__)
    // CEF 132: multi_threaded_message_loop is Win/Linux only; external_message_pump needs CefApp.
    settings.multi_threaded_message_loop = 0;
    settings.external_message_pump = 0;
    lertiva_cef_osr_mac_bootstrap();
#else
    settings.multi_threaded_message_loop = 0;
#endif
    configure_settings_paths(&settings, cef_root);
    apply_diagnose_log_settings(&settings);
#if defined(__APPLE__)
    mac_apply_main_bundle_from_argv(argc, argv, &settings);
#endif
    set_subprocess_path(&settings, subprocess_path);

    if (!browser_should_skip_execute_process(subprocess_path, argc, argv)) {
        const int exit_code = cef_execute_process(&main_args, lertiva_cef_osr_app(), nullptr);
        if (exit_code >= 0) {
            return fail("cef_execute_process child exit in browser init");
        }
    }

#if defined(__APPLE__)
    lertiva_cef_osr_mac_log_browser_bundle();
    // Settings already captured main_bundle_path; helpers must not inherit Renderer.app.
    unsetenv("LERTIVAINT_CEF_MAIN_BUNDLE_PATH");
#endif

#if defined(__APPLE__)
    mac_log_init_settings(&settings, argc, argv);
#endif
    if (cef_initialize(&main_args, &settings, lertiva_cef_osr_app(), nullptr) != 1) {
#if defined(__APPLE__)
        fprintf(stderr,
                "[lertiva_cef_osr] cef_initialize failed "
                "(see settings dump above; ~/Library/Logs may have CEF debug.log)\n");
        fflush(stderr);
#endif
        return fail("cef_initialize failed");
    }
#if defined(__APPLE__)
    fprintf(stderr, "[lertiva_cef_osr] cef_initialize ok\n");
    fflush(stderr);
#endif

#if defined(__APPLE__)
    for (int i = 0; i < 120; ++i) {
        cef_do_message_loop_work();
        std::this_thread::sleep_for(std::chrono::milliseconds(10));
    }
#endif

    g_initialized.store(true);
    return ok_status();
}

static void notify_browser_was_resized() {
    if (g_browser == nullptr) {
        return;
    }
    cef_browser_host_t* host = g_browser->get_host(g_browser);
    if (host != nullptr && host->was_resized != nullptr) {
        host->was_resized(host);
    }
    if (host != nullptr && host->invalidate != nullptr) {
        host->invalidate(host, PET_VIEW);
    }
}

extern "C" void lertiva_cef_osr_set_view(int width, int height, float device_scale) {
    refresh_osr_view_from_env();
    if (width > 0) {
        g_osr_view_w = clamp_osr_dim(width, 320, 2560);
    }
    if (height > 0) {
        g_osr_view_h = clamp_osr_dim(height, 240, 1600);
    }
    if (device_scale >= 1.0f) {
        g_osr_device_scale = device_scale > 3.0f ? 3.0f : device_scale;
    }
    char buf[32];
    std::snprintf(buf, sizeof(buf), "%d", g_osr_view_w);
    ::setenv("LERTIVAINT_OSR_VIEW_WIDTH", buf, 1);
    std::snprintf(buf, sizeof(buf), "%d", g_osr_view_h);
    ::setenv("LERTIVAINT_OSR_VIEW_HEIGHT", buf, 1);
    std::snprintf(buf, sizeof(buf), "%.3f", static_cast<double>(g_osr_device_scale));
    ::setenv("LERTIVAINT_OSR_DEVICE_SCALE", buf, 1);
    notify_browser_was_resized();
#if defined(__APPLE__)
    fprintf(stderr,
            "[lertiva_cef_osr] set_view %dx%d scale=%.2f\n",
            g_osr_view_w,
            g_osr_view_h,
            g_osr_device_scale);
    fflush(stderr);
#endif
}

extern "C" void lertiva_cef_osr_do_message_loop_work(void) {
    if (g_initialized.load()) {
        cef_do_message_loop_work();
    }
}

static bool wait_for_browser_created(int timeout_ms) {
    if (timeout_ms <= 0) {
        timeout_ms = 30000;
    }
    const auto deadline = std::chrono::steady_clock::now() +
                          std::chrono::milliseconds(timeout_ms);
    while (!g_browser_created.load(std::memory_order_acquire) &&
           std::chrono::steady_clock::now() < deadline) {
        cef_do_message_loop_work();
        std::this_thread::sleep_for(std::chrono::milliseconds(16));
    }
    return g_browser_created.load(std::memory_order_acquire);
}

static lertiva_cef_status_t navigate_impl(
    const char* url,
    lertiva_on_paint_t on_paint,
    lertiva_on_accelerated_paint_t on_accelerated,
    void* user,
    int timeout_ms) {
    if (!g_initialized.load()) {
        return fail("call lertiva_cef_osr_init first");
    }
    if (url == nullptr || on_paint == nullptr) {
        return fail("missing url or callback");
    }
    if (timeout_ms <= 0) {
        timeout_ms = 15000;
    }
    refresh_osr_view_from_env();

    g_paint_cb = on_paint;
    g_accel_cb = on_accelerated;
    g_paint_user = user;
    g_got_paint.store(false, std::memory_order_release);
    clear_last_document_title();

#if defined(__APPLE__)
    fprintf(stderr, "[lertiva_cef_osr] navigate url=%s timeout_ms=%d\n", url, timeout_ms);
    fflush(stderr);
#endif

    if (g_browser != nullptr) {
        auto* frame = g_browser->get_main_frame(g_browser);
        if (frame != nullptr) {
            cef_string_t cef_url{};
            if (set_cef_string_utf8(url, &cef_url)) {
                frame->load_url(frame, &cef_url);
            }
            cef_string_clear(&cef_url);
        }
    } else {
        cef_window_info_t window_info{};
        window_info.bounds.x = 0;
        window_info.bounds.y = 0;
        window_info.bounds.width = g_osr_view_w;
        window_info.bounds.height = g_osr_view_h;
        window_info.windowless_rendering_enabled = 1;

        cef_browser_settings_t browser_settings{};
        browser_settings.size = sizeof(browser_settings);
        browser_settings.windowless_frame_rate = 30;
        browser_settings.background_color = 0xFF0F1117u;

        cef_string_t cef_url{};
        if (!set_cef_string_utf8(url, &cef_url)) {
            return fail("url encode failed");
        }

        g_browser_created.store(false, std::memory_order_release);
#if defined(__APPLE__)
        fprintf(stderr, "[lertiva_cef_osr] create_browser async…\n");
        fflush(stderr);
#endif
        const int queued = cef_browser_host_create_browser(
            &window_info,
            client_instance(),
            &cef_url,
            &browser_settings,
            nullptr,
            nullptr);
        cef_string_clear(&cef_url);
#if defined(__APPLE__)
        fprintf(stderr, "[lertiva_cef_osr] create_browser queued=%d\n", queued);
        fflush(stderr);
#endif
        if (queued != 1) {
            return fail("create_browser failed");
        }
        const int browser_wait_ms =
            timeout_ms > 45000 ? 45000 : timeout_ms;
        if (!wait_for_browser_created(browser_wait_ms)) {
#if defined(__APPLE__)
            fprintf(stderr,
                    "[lertiva_cef_osr] browser_created timeout (%d ms)\n",
                    browser_wait_ms);
            fflush(stderr);
#endif
            return fail("browser_created timeout");
        }
        if (g_browser == nullptr) {
            return fail("create_browser failed");
        }
    }

    const auto deadline = std::chrono::steady_clock::now() +
                          std::chrono::milliseconds(timeout_ms);
    while (!g_got_paint.load(std::memory_order_acquire) &&
           std::chrono::steady_clock::now() < deadline) {
        std::this_thread::sleep_for(std::chrono::milliseconds(16));
        lertiva_cef_osr_do_message_loop_work();
    }

    if (!g_got_paint.load(std::memory_order_acquire)) {
#if defined(__APPLE__)
        fprintf(stderr, "[lertiva_cef_osr] OnPaint timeout (%d ms)\n", timeout_ms);
        fflush(stderr);
#endif
        return fail("OnPaint timeout");
    }

    if (g_paint_cb != nullptr && g_last_frame_w > 0 && g_last_frame_h > 0 &&
        !g_last_bgra.empty()) {
#if defined(__APPLE__)
        fprintf(stderr,
                "[lertiva_cef_osr] on_paint deliver %dx%d on navigate thread\n",
                g_last_frame_w,
                g_last_frame_h);
        fflush(stderr);
#endif
        g_paint_cb(
            g_paint_user,
            g_last_bgra.data(),
            g_last_frame_w,
            g_last_frame_h);
    } else if (g_paint_cb != nullptr) {
        return fail("paint callback missing frame buffer");
    }

    return ok_status();
}

extern "C" lertiva_cef_status_t lertiva_cef_osr_navigate(
    const char* url,
    lertiva_on_paint_t on_paint,
    void* user,
    int timeout_ms) {
    return navigate_impl(url, on_paint, nullptr, user, timeout_ms);
}

extern "C" lertiva_cef_status_t lertiva_cef_osr_navigate2(
    const char* url,
    lertiva_on_paint_t on_paint,
    lertiva_on_accelerated_paint_t on_accelerated,
    void* user,
    int timeout_ms) {
    return navigate_impl(url, on_paint, on_accelerated, user, timeout_ms);
}

extern "C" void lertiva_cef_osr_shutdown(void) {
    if (!g_initialized.load()) {
        return;
    }
    g_browser = nullptr;
    cef_shutdown();
    g_initialized.store(false);
}

extern "C" const char* lertiva_cef_osr_last_document_title(void) {
    return g_last_document_title;
}

namespace {

void permille_to_view_xy(int x_permille, int y_permille, int& out_x, int& out_y) {
    if (x_permille < 0) {
        x_permille = 0;
    }
    if (y_permille < 0) {
        y_permille = 0;
    }
    if (x_permille > 1000) {
        x_permille = 1000;
    }
    if (y_permille > 1000) {
        y_permille = 1000;
    }
    out_x = (x_permille * g_osr_view_w) / 1000;
    out_y = (y_permille * g_osr_view_h) / 1000;
    if (out_x < 0) {
        out_x = 0;
    }
    if (out_y < 0) {
        out_y = 0;
    }
    if (out_x >= g_osr_view_w) {
        out_x = g_osr_view_w - 1;
    }
    if (out_y >= g_osr_view_h) {
        out_y = g_osr_view_h - 1;
    }
}

cef_browser_host_t* active_host() {
    if (g_browser == nullptr) {
        return nullptr;
    }
    return g_browser->get_host(g_browser);
}

void pump_after_input(int iterations) {
    for (int i = 0; i < iterations; ++i) {
        cef_do_message_loop_work();
    }
}

int dom_key_windows_code(const char* key) {
    if (key == nullptr || key[0] == '\0') {
        return 0;
    }
    if (std::strcmp(key, "Enter") == 0) {
        return 0x0D;
    }
    if (std::strcmp(key, "Backspace") == 0) {
        return 0x08;
    }
    if (std::strcmp(key, "Tab") == 0) {
        return 0x09;
    }
    if (std::strcmp(key, "Escape") == 0) {
        return 0x1B;
    }
    if (std::strcmp(key, "ArrowLeft") == 0) {
        return 0x25;
    }
    if (std::strcmp(key, "ArrowUp") == 0) {
        return 0x26;
    }
    if (std::strcmp(key, "ArrowRight") == 0) {
        return 0x27;
    }
    if (std::strcmp(key, "ArrowDown") == 0) {
        return 0x28;
    }
    if (key[0] != '\0' && key[1] == '\0') {
        const unsigned char ch = static_cast<unsigned char>(key[0]);
        if (ch >= 0x20 && ch <= 0x7E) {
            return static_cast<int>(ch);
        }
    }
    return 0;
}

} // namespace

extern "C" lertiva_cef_status_t lertiva_cef_osr_send_input(
    const char* kind,
    int x_permille,
    int y_permille,
    const char* key_utf8) {
    if (!g_initialized.load()) {
        return fail("call lertiva_cef_osr_init first");
    }
    cef_browser_host_t* host = active_host();
    if (host == nullptr) {
        return fail("no live browser host");
    }
    if (host->set_focus != nullptr) {
        host->set_focus(host, 1);
    }
    int x = 0;
    int y = 0;
    permille_to_view_xy(x_permille, y_permille, x, y);
    cef_mouse_event_t mouse_event{};
    mouse_event.x = x;
    mouse_event.y = y;
    mouse_event.modifiers = 0;

    const char* kind_s = kind != nullptr ? kind : "";
    if (std::strcmp(kind_s, "pointer_down") == 0) {
        if (host->send_mouse_move_event != nullptr) {
            host->send_mouse_move_event(host, &mouse_event, 0);
        }
        if (host->send_mouse_click_event != nullptr) {
            host->send_mouse_click_event(host, &mouse_event, MBT_LEFT, 0, 1);
        }
    } else if (std::strcmp(kind_s, "pointer_up") == 0) {
        if (host->send_mouse_click_event != nullptr) {
            host->send_mouse_click_event(host, &mouse_event, MBT_LEFT, 1, 1);
        }
    } else if (std::strcmp(kind_s, "pointer_move") == 0) {
        if (host->send_mouse_move_event != nullptr) {
            host->send_mouse_move_event(host, &mouse_event, 0);
        }
    } else if (std::strcmp(kind_s, "wheel") == 0) {
        const int delta_y = y_permille > 500 ? -120 : 120;
        if (host->send_mouse_wheel_event != nullptr) {
            host->send_mouse_wheel_event(host, &mouse_event, 0, delta_y);
        }
    } else if (std::strcmp(kind_s, "key_down") == 0) {
        const int win_key = dom_key_windows_code(key_utf8);
        if (win_key != 0 && host->send_key_event != nullptr) {
            cef_key_event_t key_event{};
            if (key_utf8 != nullptr && key_utf8[0] != '\0' && key_utf8[1] == '\0' &&
                static_cast<unsigned char>(key_utf8[0]) >= 0x20 &&
                static_cast<unsigned char>(key_utf8[0]) <= 0x7E) {
                key_event.type = KEYEVENT_CHAR;
                key_event.character = static_cast<char16_t>(key_utf8[0]);
                key_event.unmodified_character = key_event.character;
            } else {
                key_event.type = KEYEVENT_RAWKEYDOWN;
            }
            key_event.windows_key_code = win_key;
            key_event.native_key_code = win_key;
            key_event.modifiers = 0;
            key_event.focus_on_editable_field = 1;
            host->send_key_event(host, &key_event);
            if (key_event.type == KEYEVENT_RAWKEYDOWN) {
                key_event.type = KEYEVENT_KEYUP;
                host->send_key_event(host, &key_event);
            }
        }
    } else {
        return fail("unknown input kind");
    }

    if (host->invalidate != nullptr) {
        host->invalidate(host, PET_VIEW);
    }
    pump_after_input(48);
    return ok_status();
}

extern "C" lertiva_cef_status_t lertiva_cef_osr_repaint_cached(
    lertiva_on_paint_t on_paint,
    lertiva_on_accelerated_paint_t on_accelerated,
    void* user) {
    (void)on_accelerated;
    if (!g_initialized.load()) {
        return fail("call lertiva_cef_osr_init first");
    }
    if (active_host() == nullptr) {
        return fail("no live browser host");
    }
    if (on_paint == nullptr) {
        return fail("missing on_paint");
    }
    if (g_last_bgra.empty() || g_last_frame_w <= 0 || g_last_frame_h <= 0) {
        return fail("no cached OnPaint frame");
    }
    on_paint(user, g_last_bgra.data(), g_last_frame_w, g_last_frame_h);
    return ok_status();
}
