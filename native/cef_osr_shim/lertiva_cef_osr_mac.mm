// macOS: CEF requires a custom NSApplication (see include/cef_application_mac.h).
#import <Cocoa/Cocoa.h>

#include <cstdio>
#include <cstdlib>

@protocol LertivaCrAppProtocol
- (BOOL)isHandlingSendEvent;
@end

@protocol LertivaCrAppControlProtocol
- (void)setHandlingSendEvent:(BOOL)handlingSendEvent;
@end

@interface LertivaCefApplication
    : NSApplication <LertivaCrAppProtocol, LertivaCrAppControlProtocol> {
    BOOL handlingSendEvent_;
}
@end

@implementation LertivaCefApplication
- (BOOL)isHandlingSendEvent {
    return handlingSendEvent_;
}

- (void)setHandlingSendEvent:(BOOL)handlingSendEvent {
    handlingSendEvent_ = handlingSendEvent;
}

- (void)sendEvent:(NSEvent*)event {
    const BOOL prior = handlingSendEvent_;
    handlingSendEvent_ = YES;
    [super sendEvent:event];
    handlingSendEvent_ = prior;
}
@end

static bool g_appkit_bootstrapped = false;

extern "C" void lertiva_cef_osr_mac_bootstrap(void) {
    if (g_appkit_bootstrapped) {
        return;
    }
    @autoreleasepool {
        [LertivaCefApplication sharedApplication];
        [NSApp setActivationPolicy:NSApplicationActivationPolicyProhibited];
        // Headless OSR helper — no dock icon; must still satisfy CrApp* protocols.
    }
    g_appkit_bootstrapped = true;
}

extern "C" void lertiva_cef_osr_mac_log_browser_bundle(void) {
    @autoreleasepool {
        NSBundle* main_bundle = [NSBundle mainBundle];
        const char* main_path = main_bundle.bundlePath.UTF8String;
        const char* main_id = main_bundle.bundleIdentifier.UTF8String;
        fprintf(stderr,
                "[lertiva_cef_osr] NSBundle main path=%s id=%s\n",
                main_path ? main_path : "(null)",
                main_id ? main_id : "(null)");
        const char* env_bundle = std::getenv("LERTIVAINT_CEF_MAIN_BUNDLE_PATH");
        if (env_bundle != nullptr && env_bundle[0] != '\0') {
            NSString* path = [NSString stringWithUTF8String:env_bundle];
            NSBundle* renderer = [NSBundle bundleWithPath:path];
            if (renderer != nil) {
                [renderer load];
                fprintf(stderr,
                        "[lertiva_cef_osr] renderer bundle id=%s icu=%s\n",
                        renderer.bundleIdentifier.UTF8String ?: "(null)",
                        [[path stringByAppendingString:@"/Contents/Resources/icudtl.dat"] UTF8String]);
            } else {
                fprintf(stderr,
                        "[lertiva_cef_osr] renderer bundle load failed path=%s\n",
                        env_bundle);
            }
        }
        fflush(stderr);
    }
}