// macOS: CEF requires a custom NSApplication (see include/cef_application_mac.h).
#import <Cocoa/Cocoa.h>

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