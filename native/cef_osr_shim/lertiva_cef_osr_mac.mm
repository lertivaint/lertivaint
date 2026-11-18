// macOS: CEF cef_initialize expects an NSApplication on the main thread.
#import <Cocoa/Cocoa.h>

extern "C" void lertiva_cef_osr_mac_bootstrap(void) {
    @autoreleasepool {
        [NSApplication sharedApplication];
    }
}