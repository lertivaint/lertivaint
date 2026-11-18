#include "lertiva_cef_osr_app.h"

#include "lertiva_cef_capi.h"
#include "include/capi/cef_command_line_capi.h"

#include <cstdlib>
#include <cstring>

namespace {

constexpr int kRefCount = 1;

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

bool gpu_enabled_from_env() {
    const char* e = std::getenv("LERTIVAINT_CEF_ENABLE_GPU");
    if (e == nullptr || e[0] == '\0') {
        return false;
    }
    return e[0] == '1' || e[0] == 't' || e[0] == 'T' || e[0] == 'y' || e[0] == 'Y';
}

void append_asci_switch(struct _cef_command_line_t* command_line, const char* name) {
    if (command_line == nullptr || name == nullptr || name[0] == '\0') {
        return;
    }
    cef_string_t sw{};
    if (cef_string_from_utf8(name, std::strlen(name), &sw) == 1) {
        command_line->append_switch(command_line, &sw);
        cef_string_clear(&sw);
    }
}

void CEF_CALLBACK on_before_command_line_processing(
    struct _cef_app_t* self,
    const cef_string_t* process_type,
    struct _cef_command_line_t* command_line) {
    (void)self;
    (void)process_type;
    if (!gpu_enabled_from_env()) {
        append_asci_switch(command_line, "disable-gpu");
        append_asci_switch(command_line, "disable-gpu-compositing");
        append_asci_switch(command_line, "disable-gpu-sandbox");
        append_asci_switch(command_line, "disable-gpu-process");
        append_asci_switch(command_line, "enable-software-rasterizer");
    }
    append_asci_switch(command_line, "use-mock-keychain");
}

cef_app_t g_app{};

cef_app_t* app_instance() {
    if (g_app.base.size == 0) {
        g_app.base.size = sizeof(cef_app_t);
        g_app.base.add_ref = dummy_add_ref;
        g_app.base.release = dummy_release;
        g_app.base.has_one_ref = dummy_has_one_ref;
        g_app.base.has_at_least_one_ref = dummy_has_at_least_one_ref;
        g_app.on_before_command_line_processing = on_before_command_line_processing;
    }
    return &g_app;
}

} // namespace

extern "C" cef_app_t* lertiva_cef_osr_app(void) {
    return app_instance();
}