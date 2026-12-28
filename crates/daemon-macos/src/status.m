#import <AppKit/AppKit.h>
#import <Carbon/Carbon.h>
#import <ApplicationServices/ApplicationServices.h>
#import <math.h>
#import <stdbool.h>
#import <stdint.h>

typedef struct {
    double x;
    double y;
    double width;
    double height;
} YKScreenRect;

typedef struct {
    double x;
    double y;
} YKPoint;

typedef struct {
    const char *label;
    const char *note;
    bool checked;
} YKSettingsRow;

typedef struct {
    bool secure_input;
    bool is_self_app;
    bool is_trial_field;
    bool excluded_app;
    bool power_enabled;
    bool marked_text;
    bool editable;
    bool subrole_unreadable;
} YKTargetFlags;

extern void yk_icon(size_t index, void (*install)(const uint8_t *, size_t));
extern bool yk_role_needs_editable_check(const char *role);
extern bool yk_target_eligible(
    YKTargetFlags flags,
    const char *role,
    const char *subrole
);
extern bool yk_ax_caret_valid(YKScreenRect rect);
extern bool yk_ax_caret_from_glyph(YKScreenRect glyph, YKScreenRect *out);
extern bool yk_ax_element_box_anchor(
    double pos_x,
    double pos_y,
    double width,
    double height,
    YKScreenRect *out
);
extern YKScreenRect yk_ax_caret_to_appkit(
    double ax_x,
    double ax_y,
    double ax_w,
    double ax_h,
    double primary_screen_max_y
);
extern YKPoint yk_place_popup(
    const YKScreenRect *caret,
    const YKScreenRect *screens,
    size_t screen_count,
    YKScreenRect active_screen,
    double popup_w,
    double popup_h
);
extern bool yk_popup_frame(
    const char *const *words,
    size_t count,
    int32_t selected,
    uint8_t scale,
    uint8_t *out,
    size_t len
);
extern bool yk_render_settings(
    uint8_t screen,
    int32_t hover,
    bool power,
    bool excluded,
    bool unavailable,
    const YKSettingsRow *rows,
    size_t row_count,
    uint8_t scale,
    uint8_t *out,
    size_t len
);
extern void yk_journey_frame(
    uint8_t page,
    uint32_t tick,
    uint8_t bits,
    uint8_t scale,
    uint8_t *out,
    size_t len
);
extern void yk_release_intro(void);
extern void yk_accept_suggestion(int32_t index);
extern bool yk_get_auto_capitalize(void);
extern void yk_set_auto_capitalize(bool enabled);
extern size_t yk_fallback_keys_summary(char *out, size_t len);

@class YKPopupView;
@class YKSettings;
@class YKJourney;
@class YKMenu;

static NSUserDefaults *prefs;
static NSStatusItem *item;
static NSMenuItem *permission, *reason, *hint, *retryItem;
static void (^checkPermission)(void);
static BOOL ready, trusted;
static NSPanel *panel;
static YKPopupView *strip;
static NSBitmapImageRep *popupCachedRep;
static uint64_t revision, displayed;
static NSWindow *welcome, *settings;
static NSTextField *trial;
static AXUIElementRef systemAX, previous;
static NSMutableSet<NSNumber *> *axEnabledPids;
static uint64_t generation = 1;
static NSArray<NSString *> *keys;
static YKMenu *controller;

// AX focus/eligibility cache (150 ms TTL, invalidated immediately on focus/mouse/pref changes).
static const NSTimeInterval kAXCacheTTL = 0.15;
static BOOL axCacheValid = NO;
static BOOL axCacheEligible = NO;
static NSTimeInterval axCacheTime = 0;
static uint64_t axCacheGen = 0;

static NSString *front(void) {
    return NSWorkspace.sharedWorkspace.frontmostApplication.bundleIdentifier;
}

static BOOL excluded(void) {
    NSString *bundle = front();
    return bundle && [[prefs stringArrayForKey:@"exceptions"] containsObject:bundle];
}

static uint8_t preferenceBits(void) {
    uint8_t bits = ready ? 0 : 32;
    for (NSUInteger i = 0; i < keys.count; i++) {
        if ([prefs boolForKey:keys[i]]) bits |= 1 << i;
    }
    return bits;
}

static uint64_t scopeBits(uint64_t gen) {
    uint64_t result = gen << 8;
    for (NSUInteger i = 0; i < keys.count; ++i) {
        if ([prefs boolForKey:keys[i]]) result |= 1ULL << i;
    }
    return result;
}

static void invalidateScopeCache(BOOL bumpGeneration) {
    axCacheValid = NO;
    if (bumpGeneration) {
        generation++;
    }
}

static void hidePopup(void) {
    revision++;
    [panel orderOut:nil];
}

static NSBitmapImageRep *reuseRGBRep(NSBitmapImageRep * __strong *slot, NSInteger w, NSInteger h) {
    NSBitmapImageRep *rep = *slot;
    if (!rep || rep.pixelsWide != w || rep.pixelsHigh != h) {
        rep = [[NSBitmapImageRep alloc] initWithBitmapDataPlanes:NULL
            pixelsWide:w pixelsHigh:h bitsPerSample:8 samplesPerPixel:3 hasAlpha:NO
            isPlanar:NO colorSpaceName:NSDeviceRGBColorSpace bytesPerRow:w * 3 bitsPerPixel:24];
        *slot = rep;
    }
    return rep;
}

static BOOL isSystemBundleInstall(void) {
    NSString *bundlePath = NSBundle.mainBundle.bundlePath;
    return [bundlePath hasPrefix:@"/Applications/"];
}

static NSString *systemLaunchAgentPlistPath(void) {
    return @"/Library/LaunchAgents/uz.yangi-klaviyatura.plist";
}

static NSString *userLaunchAgentPlistPath(void) {
    return [NSHomeDirectory() stringByAppendingPathComponent:
        @"Library/LaunchAgents/uz.yangi-klaviyatura.user.plist"];
}

static BOOL launchAgentEnabled(void) {
    NSString *path = isSystemBundleInstall() ? systemLaunchAgentPlistPath() : userLaunchAgentPlistPath();
    NSDictionary *dict = [NSDictionary dictionaryWithContentsOfFile:path];
    if (!dict) return NO;
    id val = dict[@"RunAtLoad"];
    return [val respondsToSelector:@selector(boolValue)] ? [val boolValue] : NO;
}

static void setLaunchAgentEnabled(BOOL enabled) {
    if (isSystemBundleInstall()) {
        NSString *sysPath = systemLaunchAgentPlistPath();
        if (![NSFileManager.defaultManager isWritableFileAtPath:sysPath]) {
            NSLog(@"Yangi: /Applications o'rnatmasi uchun tizim LaunchAgent (%@) faqat administrator huquqi bilan o'zgartiriladi; takroriy user plist yaratilmadi.", sysPath);
            return;
        }
        NSMutableDictionary *sysDict = [[NSDictionary dictionaryWithContentsOfFile:sysPath] mutableCopy];
        if (!sysDict) {
            NSLog(@"Yangi: tizim LaunchAgent fayli o'qilmadi: %@", sysPath);
            return;
        }
        sysDict[@"RunAtLoad"] = @(enabled);
        NSError *err = nil;
        NSData *xml = [NSPropertyListSerialization dataWithPropertyList:sysDict
                                                                 format:NSPropertyListXMLFormat_v1_0
                                                                options:0
                                                                  error:&err];
        if (!xml) {
            NSLog(@"Yangi: tizim LaunchAgent serializatsiya xatosi: %@", err);
            return;
        }
        if (![xml writeToFile:sysPath options:NSDataWritingAtomic error:&err]) {
            NSLog(@"Yangi: tizim LaunchAgent yozilmadi (%@): %@", sysPath, err);
        }
        return;
    }

    NSString *path = userLaunchAgentPlistPath();
    NSString *dir = [path stringByDeletingLastPathComponent];
    NSError *err = nil;
    if (![NSFileManager.defaultManager createDirectoryAtPath:dir
                                 withIntermediateDirectories:YES
                                                  attributes:nil
                                                       error:&err]) {
        NSLog(@"Yangi: LaunchAgents katalogi yaratilmadi (%@): %@", dir, err);
        return;
    }
    NSMutableDictionary *dict = [[NSDictionary dictionaryWithContentsOfFile:path] mutableCopy];
    if (!dict) {
        if (!enabled) return;
        NSString *exe = NSBundle.mainBundle.executablePath
            ?: [NSHomeDirectory() stringByAppendingPathComponent:
                @"Applications/Yangi O'zbek Klaviaturasi.app/Contents/MacOS/yangi-klaviyatura-macos"];
        NSString *logDir = [NSHomeDirectory() stringByAppendingPathComponent:@"Library/Logs/YangiKlaviyatura"];
        if (![NSFileManager.defaultManager createDirectoryAtPath:logDir
                                     withIntermediateDirectories:YES
                                                      attributes:nil
                                                           error:&err]) {
            NSLog(@"Yangi: log katalogi yaratilmadi (%@): %@", logDir, err);
        }
        dict = [@{
            @"Label": @"uz.yangi-klaviyatura.user",
            @"ProgramArguments": @[exe],
            @"RunAtLoad": @(enabled),
            @"KeepAlive": @{@"SuccessfulExit": @NO},
            @"StandardOutPath": [logDir stringByAppendingPathComponent:@"daemon.log"],
            @"StandardErrorPath": [logDir stringByAppendingPathComponent:@"daemon.err"],
        } mutableCopy];
    } else {
        dict[@"RunAtLoad"] = @(enabled);
    }
    NSData *xml = [NSPropertyListSerialization dataWithPropertyList:dict
                                                             format:NSPropertyListXMLFormat_v1_0
                                                            options:0
                                                              error:&err];
    if (!xml) {
        NSLog(@"Yangi: LaunchAgent plist yaratilmadi: %@", err);
        return;
    }
    if (![xml writeToFile:path options:NSDataWritingAtomic error:&err]) {
        NSLog(@"Yangi: LaunchAgent yozilmadi (%@): %@", path, err);
    }
}

typedef NS_ENUM(NSUInteger, YKIcon) {
    YKActive, YKOff, YKOld, YKException, YKUnavailable, YKError, YKIconCount
};
static NSImage *icons[YKIconCount];
static NSImage *loadedIcon;

static void loadIcon(const uint8_t *bytes, size_t count) {
    NSImage *image = [[NSImage alloc] initWithData:[NSData dataWithBytes:bytes length:count]];
    image.size = NSMakeSize(18, 18);
    image.template = NO;
    loadedIcon = image.valid ? image : nil;
}

static void setIcon(YKIcon icon, NSString *description) {
    if (!icons[icon]) {
        loadedIcon = nil;
        yk_icon(icon, loadIcon);
        icons[icon] = loadedIcon;
        loadedIcon = nil;
    }
    item.button.image = icons[icon];
    item.button.title = icons[icon] ? @"" : @"Ö!";
    item.button.toolTip = description;
    item.button.accessibilityLabel = [@"Yangi Klaviyatura · " stringByAppendingString:description];
}

static void refresh(void) {
    [welcome.contentView setNeedsDisplay:YES];
    [settings.contentView setNeedsDisplay:YES];
    permission.hidden = reason.hidden = hint.hidden = retryItem.hidden = ready;
    for (NSInteger i = 0; i < 5; i++) [item.menu itemAtIndex:i].hidden = !ready;
    if (!ready) {
        setIcon(trusted ? YKError : YKUnavailable,
                trusted ? @"Klaviatura qayta ulanmoqda" : @"Accessibility ruxsati kerak");
        reason.title = trusted ? @"Ruxsat bor, klaviatura hali ulanmadi" : @"Bu nusxaga Accessibility ruxsati berilmagan";
        hint.title = trusted ? @"Ulanish har soniyada qayta sinaladi." : @"Yoqilgan bölsa, eski qatorni − bilan olib, Finder’dagi ilovani + bilan qoşing.";
        permission.title = @"Accessibility’ni oçiş va ilovani Finder’da körsatiş…";
        return;
    }
    BOOL on = [prefs boolForKey:@"power"];
    BOOL old = [prefs boolForKey:@"old"];
    if (!on) setIcon(YKOff, @"Öçirilgan");
    else if (excluded()) setIcon(YKException, @"Bu ilovada öçirilgan");
    else if (old) setIcon(YKOld, @"Faol · eski yozuv");
    else setIcon(YKActive, @"Faol · yangi alifbo");
    for (NSUInteger i = 0; i < keys.count; ++i)
        [item.menu itemAtIndex:i].state = [prefs boolForKey:keys[i]];
    NSMenuItem *exception = [item.menu itemAtIndex:keys.count];
    exception.title = [NSString stringWithFormat:@"Istisno · %@", front() ?: @"—"];
    exception.state = excluded();
    exception.enabled = front().length > 0 && ![front() isEqual:NSBundle.mainBundle.bundleIdentifier];
}

static void toggleExceptionForBundle(NSString *bundle) {
    if (!bundle.length) return;
    NSMutableArray *apps = [[prefs stringArrayForKey:@"exceptions"] mutableCopy] ?: [NSMutableArray array];
    if ([apps containsObject:bundle]) [apps removeObject:bundle];
    else [apps addObject:bundle];
    [prefs setObject:apps forKey:@"exceptions"];
    invalidateScopeCache(YES);
    hidePopup();
    refresh();
}

void yk_toggle(int index) {
    if (index < 0 || (NSUInteger)index >= keys.count) return;
    NSString *key = keys[index];
    [prefs setBool:![prefs boolForKey:key] forKey:key];
    invalidateScopeCache(YES);
    hidePopup();
    refresh();
}

// Secure Event Input and unknown AX targets must pass through before Unicode extraction.
bool yk_ready(void) { return ready; }
uint64_t yk_generation(void) { return generation; }
void yk_invalidate_scope(void) { invalidateScopeCache(NO); }

// Electron/Chromium va Firefox/Zen ilovalari Accessibility daraxtini faqat
// AXManualAccessibility yoki AXEnhancedUserInterface yoqilganda beradi.
static void enableWebAppAccessibility(NSRunningApplication *app) {
    if (!ready || !app) return;
    pid_t pid = app.processIdentifier;
    if (pid <= 0 || [app.bundleIdentifier isEqual:NSBundle.mainBundle.bundleIdentifier]) return;
    NSNumber *key = @(pid);
    if ([axEnabledPids containsObject:key]) return;
    [axEnabledPids addObject:key];
    AXUIElementRef axApp = AXUIElementCreateApplication(pid);
    if (!axApp) return;
    AXUIElementSetMessagingTimeout(axApp, 0.04);
    AXError err = AXUIElementSetAttributeValue(axApp, CFSTR("AXManualAccessibility"), kCFBooleanTrue);
    if (err == kAXErrorAttributeUnsupported) {
        Boolean settable = false;
        if (AXUIElementIsAttributeSettable(axApp, CFSTR("AXEnhancedUserInterface"), &settable) == kAXErrorSuccess && settable) {
            AXUIElementSetAttributeValue(axApp, CFSTR("AXEnhancedUserInterface"), kCFBooleanTrue);
        }
    }
    CFRelease(axApp);
}

static BOOL queryEditableForRole(AXUIElementRef focus, NSString *roleStr) {
    if (!roleStr || !yk_role_needs_editable_check(roleStr.UTF8String)) {
        return NO;
    }
    Boolean settable = false;
    if (AXUIElementIsAttributeSettable(focus, kAXValueAttribute, &settable) == kAXErrorSuccess && settable) {
        return YES;
    }
    CFTypeRef selRange = NULL;
    if (AXUIElementCopyAttributeValue(focus, kAXSelectedTextRangeAttribute, &selRange) == kAXErrorSuccess && selRange) {
        CFRelease(selRange);
        return YES;
    }
    return NO;
}

static BOOL queryMarkedText(AXUIElementRef focus) {
    CFTypeRef markedVal = NULL;
    if (AXUIElementCopyAttributeValue(focus, CFSTR("AXMarkedTextRange"), &markedVal) == kAXErrorSuccess && markedVal) {
        BOOL hasMarked = NO;
        if (CFGetTypeID(markedVal) == AXValueGetTypeID()) {
            CFRange range = {0, 0};
            if (AXValueGetValue((AXValueRef)markedVal, kAXValueTypeCFRange, &range) && range.length > 0) {
                hasMarked = YES;
            }
        }
        CFRelease(markedVal);
        return hasMarked;
    }
    return NO;
}

uint64_t yk_scope(void) {
    if (!ready) return 0;
    BOOL secure = IsSecureEventInputEnabled();
    BOOL excl = excluded();
    BOOL power = [prefs boolForKey:@"power"];
    BOOL isSelf = NSApp.active;
    BOOL isTrial = (welcome.keyWindow && trial.currentEditor != nil);

    if (isSelf) {
        YKTargetFlags selfFlags = {
            .secure_input = secure ? true : false,
            .is_self_app = true,
            .is_trial_field = isTrial ? true : false,
            .excluded_app = excl ? true : false,
            .power_enabled = power ? true : false,
            .marked_text = false,
            .editable = false,
            .subrole_unreadable = false,
        };
        bool ok = yk_target_eligible(selfFlags, NULL, NULL);
        return ok ? scopeBits(generation) : 0;
    }
    if (secure || excl || !power) {
        return 0;
    }

    NSTimeInterval now = NSProcessInfo.processInfo.systemUptime;
    if (axCacheValid && axCacheGen == generation && (now - axCacheTime) < kAXCacheTTL) {
        return axCacheEligible ? scopeBits(generation) : 0;
    }

    AXUIElementRef focus = NULL;
    if (AXUIElementCopyAttributeValue(systemAX, kAXFocusedUIElementAttribute, (CFTypeRef *)&focus) != kAXErrorSuccess || !focus) {
        axCacheValid = YES;
        axCacheEligible = NO;
        axCacheTime = now;
        axCacheGen = generation;
        return 0;
    }
    if (!previous || !CFEqual(previous, focus)) {
        if (previous) CFRelease(previous);
        previous = (AXUIElementRef)CFRetain(focus);
        generation++;
    }
    AXUIElementSetMessagingTimeout(focus, 0.04);

    CFTypeRef role = NULL, sub = NULL;
    AXError r = AXUIElementCopyAttributeValue(focus, kAXRoleAttribute, &role);
    AXError s = AXUIElementCopyAttributeValue(focus, kAXSubroleAttribute, &sub);
    NSString *roleStr = (r == kAXErrorSuccess && role && CFGetTypeID(role) == CFStringGetTypeID())
        ? (__bridge NSString *)role : nil;
    NSString *subroleStr = (s == kAXErrorSuccess && sub && CFGetTypeID(sub) == CFStringGetTypeID())
        ? (__bridge NSString *)sub : nil;
    // Fail closed if subrole lookup errors out (e.g. IPC timeout) rather than assuming non-secure.
    BOOL subroleUnreadable = (s != kAXErrorSuccess &&
                              s != kAXErrorAttributeUnsupported &&
                              s != kAXErrorNoValue);
    BOOL editable = queryEditableForRole(focus, roleStr);
    BOOL markedText = queryMarkedText(focus);

    YKTargetFlags targetFlags = {
        .secure_input = secure ? true : false,
        .is_self_app = false,
        .is_trial_field = false,
        .excluded_app = excl ? true : false,
        .power_enabled = power ? true : false,
        .marked_text = markedText ? true : false,
        .editable = editable ? true : false,
        .subrole_unreadable = subroleUnreadable ? true : false,
    };
    bool ok = yk_target_eligible(targetFlags, roleStr.UTF8String, subroleStr.UTF8String);

    if (role) CFRelease(role);
    if (sub) CFRelease(sub);
    CFRelease(focus);

    axCacheValid = YES;
    axCacheEligible = ok ? YES : NO;
    axCacheTime = now;
    axCacheGen = generation;
    return ok ? scopeBits(generation) : 0;
}

@interface YKPopupView : NSImageView
@property NSInteger rowCount;
@end

@implementation YKPopupView
- (BOOL)acceptsFirstMouse:(NSEvent *)event { return YES; }
- (void)mouseDown:(NSEvent *)event {
    if (self.rowCount <= 0) return;
    NSPoint p = [self convertPoint:event.locationInWindow fromView:nil];
    CGFloat topY = self.bounds.size.height - p.y;
    NSInteger idx = (NSInteger)floor((topY - 5.0) / 38.0);
    if (idx >= 0 && idx < self.rowCount) {
        yk_accept_suggestion((int32_t)idx);
    }
}
@end

static BOOL copyAXRectForParam(
    AXUIElementRef element,
    CFStringRef attr,
    CFTypeRef param,
    CGRect *outRect
) {
    CFTypeRef bounds = NULL;
    if (AXUIElementCopyParameterizedAttributeValue(element, attr, param, &bounds) != kAXErrorSuccess || !bounds) {
        return NO;
    }
    BOOL ok = (CFGetTypeID(bounds) == AXValueGetTypeID() &&
               AXValueGetValue((AXValueRef)bounds, kAXValueTypeCGRect, outRect));
    CFRelease(bounds);
    return ok;
}

// Queries the AX caret rectangle in top-left screen coordinates using layered fallbacks
// so Electron/Chromium/WebKit editors (where 0-length caret bounds collapse to height 0)
// still anchor the popup next to the cursor or compact text input.
static BOOL queryAXCaretRect(AXUIElementRef element, CGRect *outRect) {
    if (!element || !outRect) return NO;

    // Layer 1 & Layer 2: kAXSelectedTextRangeAttribute -> AXBoundsForRange.
    CFTypeRef rangeVal = NULL;
    if (AXUIElementCopyAttributeValue(element, kAXSelectedTextRangeAttribute, &rangeVal) == kAXErrorSuccess && rangeVal) {
        CGRect rect = CGRectZero;
        if (copyAXRectForParam(element, kAXBoundsForRangeParameterizedAttribute, rangeVal, &rect)) {
            YKScreenRect sr = { rect.origin.x, rect.origin.y, rect.size.width, rect.size.height };
            if (yk_ax_caret_valid(sr)) {
                CFRelease(rangeVal);
                *outRect = rect;
                return YES;
            }
        }

        // Layer 2 (Electron/Chromium adjacent glyph): measure preceding character and anchor at right edge.
        if (CFGetTypeID(rangeVal) == AXValueGetTypeID()) {
            CFRange cfRange = {0, 0};
            if (AXValueGetValue((AXValueRef)rangeVal, kAXValueTypeCFRange, &cfRange) && cfRange.location > 0) {
                CFRange prevRange = CFRangeMake(cfRange.location - 1, 1);
                AXValueRef prevRangeVal = AXValueCreate(kAXValueTypeCFRange, &prevRange);
                if (prevRangeVal) {
                    CGRect glyphRect = CGRectZero;
                    if (copyAXRectForParam(element, kAXBoundsForRangeParameterizedAttribute, prevRangeVal, &glyphRect)) {
                        YKScreenRect glyph = {
                            glyphRect.origin.x, glyphRect.origin.y,
                            glyphRect.size.width, glyphRect.size.height
                        };
                        YKScreenRect anchored = {0, 0, 0, 0};
                        if (yk_ax_caret_from_glyph(glyph, &anchored)) {
                            CFRelease(prevRangeVal);
                            CFRelease(rangeVal);
                            *outRect = CGRectMake(anchored.x, anchored.y, anchored.width, anchored.height);
                            return YES;
                        }
                    }
                    CFRelease(prevRangeVal);
                }
            }
        }
        CFRelease(rangeVal);
    }

    // Layer 3 (TextMarkerRange for WebKit/Chromium contenteditable):
    // AXSelectedTextMarkerRange -> AXBoundsForTextMarkerRange, expanding collapsed markers by one glyph.
    CFTypeRef markerRange = NULL;
    if (AXUIElementCopyAttributeValue(element, CFSTR("AXSelectedTextMarkerRange"), &markerRange) == kAXErrorSuccess && markerRange) {
        CGRect rect = CGRectZero;
        if (copyAXRectForParam(element, CFSTR("AXBoundsForTextMarkerRange"), markerRange, &rect)) {
            YKScreenRect sr = { rect.origin.x, rect.origin.y, rect.size.width, rect.size.height };
            if (yk_ax_caret_valid(sr)) {
                CFRelease(markerRange);
                *outRect = rect;
                return YES;
            }
        }

        CFTypeRef startMarker = NULL;
        if (AXUIElementCopyParameterizedAttributeValue(
                element,
                CFSTR("AXStartTextMarkerForTextMarkerRange"),
                markerRange,
                &startMarker) == kAXErrorSuccess && startMarker) {
            CFTypeRef prevMarker = NULL;
            if (AXUIElementCopyParameterizedAttributeValue(
                    element,
                    CFSTR("AXPreviousTextMarkerForTextMarker"),
                    startMarker,
                    &prevMarker) == kAXErrorSuccess && prevMarker) {
                const void *pair[2] = { prevMarker, startMarker };
                CFArrayRef markers = CFArrayCreate(kCFAllocatorDefault, pair, 2, &kCFTypeArrayCallBacks);
                if (markers) {
                    CFTypeRef expandedRange = NULL;
                    if (AXUIElementCopyParameterizedAttributeValue(
                            element,
                            CFSTR("AXTextMarkerRangeForUnorderedTextMarkers"),
                            markers,
                            &expandedRange) == kAXErrorSuccess && expandedRange) {
                        CGRect glyphRect = CGRectZero;
                        if (copyAXRectForParam(element, CFSTR("AXBoundsForTextMarkerRange"), expandedRange, &glyphRect)) {
                            YKScreenRect glyph = {
                                glyphRect.origin.x, glyphRect.origin.y,
                                glyphRect.size.width, glyphRect.size.height
                            };
                            YKScreenRect anchored = {0, 0, 0, 0};
                            if (yk_ax_caret_from_glyph(glyph, &anchored)) {
                                CFRelease(expandedRange);
                                CFRelease(markers);
                                CFRelease(prevMarker);
                                CFRelease(startMarker);
                                CFRelease(markerRange);
                                *outRect = CGRectMake(anchored.x, anchored.y, anchored.width, anchored.height);
                                return YES;
                            }
                        }
                        CFRelease(expandedRange);
                    }
                    CFRelease(markers);
                }
                CFRelease(prevMarker);
            }
            CFRelease(startMarker);
        }
        CFRelease(markerRange);
    }

    // Layer 4 (Element frame fallback for small text inputs / chat boxes).
    CFTypeRef posVal = NULL;
    CFTypeRef sizeVal = NULL;
    AXError posErr = AXUIElementCopyAttributeValue(element, kAXPositionAttribute, &posVal);
    AXError sizeErr = AXUIElementCopyAttributeValue(element, kAXSizeAttribute, &sizeVal);
    BOOL hasBox = NO;
    if (posErr == kAXErrorSuccess && posVal && sizeErr == kAXErrorSuccess && sizeVal &&
        CFGetTypeID(posVal) == AXValueGetTypeID() && CFGetTypeID(sizeVal) == AXValueGetTypeID()) {
        CGPoint pos = CGPointZero;
        CGSize size = CGSizeZero;
        if (AXValueGetValue((AXValueRef)posVal, kAXValueTypeCGPoint, &pos) &&
            AXValueGetValue((AXValueRef)sizeVal, kAXValueTypeCGSize, &size)) {
            YKScreenRect anchored = {0, 0, 0, 0};
            if (yk_ax_element_box_anchor(pos.x, pos.y, size.width, size.height, &anchored)) {
                *outRect = CGRectMake(anchored.x, anchored.y, anchored.width, anchored.height);
                hasBox = YES;
            }
        }
    }
    if (posVal) CFRelease(posVal);
    if (sizeVal) CFRelease(sizeVal);
    return hasBox;
}

static void showPopup(NSArray<NSString *> *words, int32_t selected) {
    NSUInteger count = MIN(words.count, (NSUInteger)5);
    if (count == 0) {
        hidePopup();
        return;
    }
    NSInteger width = 282;
    NSInteger height = 10 + 38 * (NSInteger)count;

    NSArray<NSScreen *> *allScreens = NSScreen.screens;
    NSUInteger screenCount = allScreens.count;
    YKScreenRect *screenRects = screenCount > 0 ? calloc(screenCount, sizeof(YKScreenRect)) : NULL;
    for (NSUInteger i = 0; i < screenCount; i++) {
        NSRect vf = allScreens[i].visibleFrame;
        screenRects[i] = (YKScreenRect){ vf.origin.x, vf.origin.y, vf.size.width, vf.size.height };
    }
    NSScreen *activeScreen = NSScreen.mainScreen ?: allScreens.firstObject;
    NSRect activeVF = activeScreen ? activeScreen.visibleFrame : NSMakeRect(0, 0, 1440, 900);
    YKScreenRect activeRect = { activeVF.origin.x, activeVF.origin.y, activeVF.size.width, activeVF.size.height };

    BOOL hasCaret = NO;
    YKScreenRect caretRect = {0, 0, 0, 0};
    CGRect axCaret = CGRectZero;
    if (welcome.keyWindow && trial.currentEditor) {
        NSTextView *editor = (NSTextView *)trial.currentEditor;
        NSRect r = [editor firstRectForCharacterRange:editor.selectedRange actualRange:NULL];
        if (r.size.height > 0) {
            caretRect = (YKScreenRect){ r.origin.x, r.origin.y, r.size.width, r.size.height };
            hasCaret = YES;
        }
    } else if (previous && queryAXCaretRect(previous, &axCaret)) {
        double primaryMaxY = allScreens.firstObject ? NSMaxY(allScreens.firstObject.frame) : NSMaxY(activeVF);
        caretRect = yk_ax_caret_to_appkit(
            axCaret.origin.x, axCaret.origin.y, axCaret.size.width, axCaret.size.height, primaryMaxY);
        hasCaret = YES;
    }

    YKPoint point = yk_place_popup(
        hasCaret ? &caretRect : NULL,
        screenRects,
        screenCount,
        activeRect,
        (double)width,
        (double)height
    );
    free(screenRects);

    // Pick backing scale factor from the screen that actually hosts the popup.
    NSScreen *targetScreen = activeScreen;
    NSPoint center = NSMakePoint(point.x + width / 2.0, point.y + height / 2.0);
    for (NSScreen *s in allScreens) {
        if (NSPointInRect(center, s.frame)) {
            targetScreen = s;
            break;
        }
    }
    NSInteger scale = (targetScreen && targetScreen.backingScaleFactor >= 2.0) ? 2 : 1;

    NSBitmapImageRep *rep = reuseRGBRep(&popupCachedRep, width * scale, height * scale);
    const char *cwords[5] = {NULL, NULL, NULL, NULL, NULL};
    for (NSUInteger i = 0; i < count; i++) {
        cwords[i] = words[i].UTF8String;
    }
    if (!rep || !yk_popup_frame(cwords, count, selected, (uint8_t)scale, rep.bitmapData, (size_t)(width * height * scale * scale * 3))) {
        hidePopup();
        return;
    }
    NSImage *image = [[NSImage alloc] initWithSize:NSMakeSize(width, height)];
    [image addRepresentation:rep];
    strip.rowCount = (NSInteger)count;
    strip.image = image;
    [panel setFrame:NSMakeRect(point.x, point.y, width, height) display:YES];
    strip.frame = NSMakeRect(0, 0, width, height);
    [panel orderFrontRegardless];
}

bool yk_popup_visible(void) { return displayed == revision && panel.visible; }

bool yk_mouse_in_popup(void) {
    return panel && panel.visible && NSPointInRect(NSEvent.mouseLocation, panel.frame);
}

void yk_show_suggestions(const char *const *words, size_t count, int32_t selected) {
    uint64_t seq = ++revision, scope = generation;
    if (!words || count == 0 || IsSecureEventInputEnabled()) {
        [panel orderOut:nil];
        return;
    }
    NSUInteger n = MIN((NSUInteger)count, (NSUInteger)5);
    NSMutableArray<NSString *> *list = [NSMutableArray arrayWithCapacity:n];
    for (NSUInteger i = 0; i < n; i++) {
        if (words[i]) {
            NSString *s = [NSString stringWithUTF8String:words[i]];
            if (s) [list addObject:s];
        }
    }
    if (list.count == 0) {
        [panel orderOut:nil];
        return;
    }
    dispatch_async(dispatch_get_main_queue(), ^{
        if (seq != revision || scope != generation) return;
        if (!yk_scope() || scope != generation) { [panel orderOut:nil]; return; }
        showPopup(list, selected);
        if (panel.visible) displayed = seq;
    });
}

@interface YKSettings : NSView
@property NSInteger tab;
@property NSInteger hover;
@property NSInteger appPage;
@property NSArray<NSDictionary<NSString *, NSString *> *> *appsList;
@property NSBitmapImageRep *cachedRep;
@property NSTrackingArea *trackingArea;
- (void)reloadApps;
@end

@interface YKMenu : NSObject <NSMenuDelegate, NSApplicationDelegate, NSWindowDelegate>
- (void)intro;
- (void)showSettings:(id)sender;
@end

@implementation YKSettings
- (instancetype)initWithFrame:(NSRect)frameRect {
    self = [super initWithFrame:frameRect];
    if (self) {
        _tab = 0;
        _hover = -1;
        _appPage = 0;
        [self reloadApps];
    }
    return self;
}
- (BOOL)isFlipped { return YES; }
- (BOOL)acceptsFirstResponder { return YES; }

- (void)updateTrackingAreas {
    [super updateTrackingAreas];
    if (self.trackingArea) {
        [self removeTrackingArea:self.trackingArea];
    }
    self.trackingArea = [[NSTrackingArea alloc] initWithRect:self.bounds
        options:(NSTrackingMouseMoved | NSTrackingMouseEnteredAndExited |
                 NSTrackingActiveInKeyWindow | NSTrackingInVisibleRect)
        owner:self userInfo:nil];
    [self addTrackingArea:self.trackingArea];
}

- (void)reloadApps {
    NSMutableDictionary<NSString *, NSString *> *byBundle = [NSMutableDictionary dictionary];
    NSString *selfBundle = NSBundle.mainBundle.bundleIdentifier;
    for (NSRunningApplication *app in NSWorkspace.sharedWorkspace.runningApplications) {
        if (app.activationPolicy == NSApplicationActivationPolicyRegular && app.bundleIdentifier.length > 0) {
            if ([app.bundleIdentifier isEqualToString:selfBundle]) continue;
            byBundle[app.bundleIdentifier] = app.localizedName.length > 0 ? app.localizedName : app.bundleIdentifier;
        }
    }
    for (NSString *bundle in ([prefs stringArrayForKey:@"exceptions"] ?: @[])) {
        if (bundle.length == 0 || [bundle isEqualToString:selfBundle]) continue;
        if (!byBundle[bundle]) {
            NSString *shortName = bundle.pathExtension.length > 0 ? bundle.pathExtension : bundle;
            byBundle[bundle] = shortName;
        }
    }
    NSMutableArray<NSDictionary<NSString *, NSString *> *> *entries = [NSMutableArray arrayWithCapacity:byBundle.count];
    for (NSString *bundle in byBundle) {
        [entries addObject:@{@"name": byBundle[bundle], @"bundle": bundle}];
    }
    [entries sortUsingComparator:^NSComparisonResult(NSDictionary *a, NSDictionary *b) {
        NSComparisonResult cmp = [a[@"name"] localizedCaseInsensitiveCompare:b[@"name"]];
        return cmp != NSOrderedSame ? cmp : [a[@"bundle"] localizedCaseInsensitiveCompare:b[@"bundle"]];
    }];
    self.appsList = entries;
    NSInteger maxPage = entries.count > 0 ? (NSInteger)((entries.count - 1) / 3) : 0;
    if (self.appPage > maxPage) self.appPage = maxPage;
}

- (NSInteger)visibleRowCount {
    switch (self.tab) {
        case 0: return 4;
        case 1: return 4;
        case 2: {
            NSInteger start = self.appPage * 3;
            if (start >= (NSInteger)self.appsList.count) return 1; // "Oçiq ilova topilmadi"
            return MIN(3, (NSInteger)self.appsList.count - start);
        }
        default: return 3;
    }
}

- (NSInteger)hitTestPoint:(NSPoint)p {
    // Tabs (left sidebar): j = 0..3 -> hover 10..13
    if (p.x >= 12 && p.x < 174 && p.y >= 83 && p.y < 83 + 4 * 46) {
        NSInteger rel = (NSInteger)p.y - 83;
        if (rel % 46 < 40) {
            return 10 + (rel / 46);
        }
    }
    // Ilovalar footer buttons: 7 (refresh), 8 (prev), 9 (next)
    if (self.tab == 2 && p.y >= 326 && p.y < 374) {
        if (p.x >= 208 && p.x < 418) return 7;
        if (p.x >= 418 && p.x < 521) return 8;
        if (p.x >= 521 && p.x < 624) return 9;
    }
    // Rows: 0..visibleRowCount-1 (synced with Slint compact geometry for 4 rows)
    NSInteger count = [self visibleRowCount];
    if (p.x >= 194 && p.x < 652 && p.y >= 76 && p.y < 326) {
        CGFloat pitch = (count > 3) ? 60.0 : 72.0;
        CGFloat rowH = (count > 3) ? 58.0 : 70.0;
        for (NSInteger i = 0; i < count; i++) {
            CGFloat yTop = 76.0 + i * pitch;
            CGFloat yBot = yTop + rowH;
            if (p.y >= yTop && p.y < yBot) {
                return i;
            }
        }
    }
    return -1;
}

- (void)activateTarget:(NSInteger)target {
    if (target >= 10 && target <= 13) {
        self.tab = target - 10;
        self.hover = -1;
        if (self.tab == 2) [self reloadApps];
        [self setNeedsDisplay:YES];
        return;
    }
    if (self.tab == 0) {
        if (target == 0) yk_toggle(0);
        else if (target == 1) yk_toggle(1);
        else if (target == 2) {
            setLaunchAgentEnabled(!launchAgentEnabled());
            [self setNeedsDisplay:YES];
        } else if (target == 3) {
            [controller intro];
        }
    } else if (self.tab == 1) {
        if (target == 0) yk_toggle(2);
        else if (target == 1) yk_toggle(3);
        else if (target == 2) {
            yk_set_auto_capitalize(!yk_get_auto_capitalize());
            [self setNeedsDisplay:YES];
        }
    } else if (self.tab == 2) {
        if (target == 7) {
            [self reloadApps];
            [self setNeedsDisplay:YES];
        } else if (target == 8) {
            if (self.appPage > 0) {
                self.appPage--;
                [self setNeedsDisplay:YES];
            }
        } else if (target == 9) {
            if ((self.appPage + 1) * 3 < (NSInteger)self.appsList.count) {
                self.appPage++;
                [self setNeedsDisplay:YES];
            }
        } else if (target >= 0 && target < 3) {
            NSInteger idx = self.appPage * 3 + target;
            if (idx >= 0 && idx < (NSInteger)self.appsList.count) {
                toggleExceptionForBundle(self.appsList[idx][@"bundle"]);
            }
        }
    }
}

- (void)drawRect:(NSRect)rect {
    NSInteger scale = self.window.backingScaleFactor >= 2.0 ? 2 : 1;
    NSInteger w = 660 * scale, h = 396 * scale;
    NSBitmapImageRep *rep = reuseRGBRep(&_cachedRep, w, h);
    if (!rep) return;

    NSMutableArray<NSString *> *labels = [NSMutableArray array];
    NSMutableArray<NSString *> *notes = [NSMutableArray array];
    BOOL checks[4] = {NO, NO, NO, NO};

    if (self.tab == 0) {
        [labels addObjectsFromArray:@[
            @"Klaviatura",
            @"Eski yozuv",
            @"macOS bilan işga tuşiriş",
            @"Birinçi söz…  ›"
        ]];
        [notes addObjectsFromArray:@[
            @"Barcha ilovalarda klaviaturani yoqiş",
            @"Oʻ va Gʻ bilan yoziş",
            @"Hisobga kirganingizda avtomatik yoqiladi",
            @""
        ]];
        checks[0] = [prefs boolForKey:@"power"];
        checks[1] = [prefs boolForKey:@"old"];
        checks[2] = launchAgentEnabled();
        checks[3] = NO;
    } else if (self.tab == 1) {
        char fallbackBuf[256] = {0};
        yk_fallback_keys_summary(fallbackBuf, sizeof(fallbackBuf));
        NSString *fallbackNote = [NSString stringWithUTF8String:fallbackBuf] ?: @"settings.txt";
        [labels addObjectsFromArray:@[
            @"Söz takliflari",
            @"Til modeli",
            @"Gap boşida katta harf",
            @"Zaxira tugmalar"
        ]];
        [notes addObjectsFromArray:@[
            @"Yozayotganda luğatdan söz taklif qiliş",
            @"Söz tanlaşda kontekstni hisobga oliş",
            @"Nuqtadan keyin birinçi harfni katta qiliş",
            fallbackNote
        ]];
        checks[0] = [prefs boolForKey:@"suggest"];
        checks[1] = [prefs boolForKey:@"model"];
        checks[2] = yk_get_auto_capitalize() ? YES : NO;
        checks[3] = NO;
    } else if (self.tab == 2) {
        NSArray<NSString *> *exclusions = [prefs stringArrayForKey:@"exceptions"] ?: @[];
        NSInteger start = self.appPage * 3;
        if (start >= (NSInteger)self.appsList.count) {
            [labels addObject:@"Oçiq ilova topilmadi"];
            [notes addObject:@"Ilovani oçib, röyxatni yangilang."];
            checks[0] = NO;
        } else {
            NSInteger count = MIN(3, (NSInteger)self.appsList.count - start);
            for (NSInteger i = 0; i < count; i++) {
                NSDictionary<NSString *, NSString *> *entry = self.appsList[start + i];
                NSString *bundle = entry[@"bundle"];
                BOOL isExcl = [exclusions containsObject:bundle];
                [labels addObject:entry[@"name"]];
                [notes addObject:[NSString stringWithFormat:@"%@ · %@",
                    isExcl ? @"Öçirilgan" : @"Yoqilgan", bundle]];
                checks[i] = !isExcl;
            }
        }
    } else {
        [labels addObjectsFromArray:@[
            @"Oflayn işlaydi",
            @"Parol va Secure Input himoyasi",
            @"Telemetriya yöq"
        ]];
        [notes addObjectsFromArray:@[
            @"Barça matn şu qurilmada qayta işlanadi, internetga yuborilmaydi.",
            @"Parol maydonlari va himoyalangan kiritişda avtomatik töxtaydi.",
            @"Heç qanday kuzatuv yoki tahlil ma’lumotlari yiğilmaydi."
        ]];
    }

    YKSettingsRow rows[4];
    NSUInteger rowCount = MIN(labels.count, (NSUInteger)4);
    for (NSUInteger i = 0; i < rowCount; i++) {
        rows[i].label = labels[i].UTF8String;
        rows[i].note = notes[i].UTF8String;
        rows[i].checked = checks[i] ? true : false;
    }

    yk_render_settings(
        (uint8_t)self.tab,
        (int32_t)self.hover,
        [prefs boolForKey:@"power"] ? true : false,
        excluded() ? true : false,
        !ready,
        rows,
        rowCount,
        (uint8_t)scale,
        rep.bitmapData,
        (size_t)(w * h * 3)
    );
    [rep drawInRect:self.bounds fromRect:NSZeroRect operation:NSCompositingOperationCopy
           fraction:1 respectFlipped:YES hints:nil];
}

- (void)mouseMoved:(NSEvent *)event {
    NSPoint p = [self convertPoint:event.locationInWindow fromView:nil];
    NSInteger h = [self hitTestPoint:p];
    if (h != self.hover) {
        self.hover = h;
        [self setNeedsDisplay:YES];
    }
}

- (void)mouseExited:(NSEvent *)event {
    if (self.hover != -1) {
        self.hover = -1;
        [self setNeedsDisplay:YES];
    }
}

- (void)mouseDown:(NSEvent *)event {
    NSPoint p = [self convertPoint:event.locationInWindow fromView:nil];
    NSInteger target = [self hitTestPoint:p];
    if (target >= 0) {
        [self activateTarget:target];
    }
}

- (void)keyDown:(NSEvent *)event {
    unsigned short code = event.keyCode;
    if (code == 53) { // Escape
        [self.window close];
        return;
    }
    if (code == 48 || code == 123 || code == 124) { // Tab / Shift+Tab / Left / Right
        BOOL backward = (code == 123) || (code == 48 && (event.modifierFlags & NSEventModifierFlagShift) != 0);
        self.tab = (self.tab + (backward ? 3 : 1)) % 4;
        self.hover = -1;
        if (self.tab == 2) [self reloadApps];
        [self setNeedsDisplay:YES];
        return;
    }
    if (code == 125 || code == 126) { // Down / Up
        NSInteger count = [self visibleRowCount];
        if (count <= 0) return;
        if (self.hover < 0 || self.hover >= count) {
            self.hover = (code == 125) ? 0 : (count - 1);
        } else {
            self.hover = (self.hover + (code == 125 ? 1 : count - 1)) % count;
        }
        [self setNeedsDisplay:YES];
        return;
    }
    if (code == 36 || code == 76 || code == 49) { // Return / Enter / Space
        if (self.hover >= 0) {
            [self activateTarget:self.hover];
        }
        return;
    }
    [super keyDown:event];
}
@end

@interface YKJourney : NSView
@property NSInteger page;
@property NSTimeInterval began;
@property NSTimer *animation;
@property NSButton *grant;
@property NSBitmapImageRep *cachedRep;
- (void)go:(NSInteger)page;
@end

@implementation YKJourney
- (BOOL)isFlipped { return YES; }
- (BOOL)acceptsFirstResponder { return YES; }
- (void)go:(NSInteger)page {
    invalidateScopeCache(YES);
    hidePopup();
    [self.animation invalidate];
    self.animation = nil;
    if (page > 4) {
        [prefs setBool:YES forKey:@"introduced"];
        self.cachedRep = nil;
        yk_release_intro();
        [welcome close];
        [trial setStringValue:@""];
        return;
    }
    self.page = MAX(0, page);
    self.began = NSProcessInfo.processInfo.systemUptime;
    trial.hidden = page != 2;
    [welcome makeFirstResponder:page == 2 ? (NSResponder *)trial : self];
    [self setNeedsDisplay:YES];
    if (page == 2 || page == 3 || [prefs boolForKey:@"still"] ||
        NSWorkspace.sharedWorkspace.accessibilityDisplayShouldReduceMotion) return;
    self.animation = [NSTimer scheduledTimerWithTimeInterval:1.0 / 30 repeats:YES block:^(NSTimer *timer) {
        NSTimeInterval elapsed = NSProcessInfo.processInfo.systemUptime - self.began;
        if (!welcome.visible || elapsed >= (self.page == 4 ? 1.9 : 1.15)) [timer invalidate];
        [self setNeedsDisplay:YES];
    }];
}
- (void)drawRect:(NSRect)rect {
    self.grant.hidden = ready;
    NSInteger scale = self.window.backingScaleFactor >= 2.0 ? 2 : 1;
    NSInteger w = 800 * scale, h = 520 * scale;
    NSBitmapImageRep *rep = reuseRGBRep(&_cachedRep, w, h);
    if (!rep) return;
    uint8_t bits = preferenceBits();
    BOOL still = [prefs boolForKey:@"still"] || NSWorkspace.sharedWorkspace.accessibilityDisplayShouldReduceMotion;
    uint32_t tick = still ? 2000 : MIN(3000, (uint32_t)((NSProcessInfo.processInfo.systemUptime - self.began) * 1000));
    yk_journey_frame((uint8_t)self.page, tick, bits | (still ? 64 : 0), (uint8_t)scale, rep.bitmapData, (size_t)(w * h * 3));
    [rep drawInRect:self.bounds fromRect:NSZeroRect operation:NSCompositingOperationCopy
           fraction:1 respectFlipped:YES hints:nil];
}
- (void)keyDown:(NSEvent *)event {
    if (event.keyCode == 36 || event.keyCode == 124) [self go:self.page + 1];
    else if (event.keyCode == 123) [self go:self.page - 1];
    else [super keyDown:event];
}
- (void)mouseDown:(NSEvent *)event {
    NSPoint p = [self convertPoint:event.locationInWindow fromView:nil];
    if (NSPointInRect(p, NSMakeRect(602, 438, 164, 52))) [self go:self.page + 1];
    else if (NSPointInRect(p, NSMakeRect(24, 438, 142, 52))) [self go:self.page - 1];
    else if (NSPointInRect(p, NSMakeRect(680, 18, 36, 36))) {
        [prefs setBool:![prefs boolForKey:@"still"] forKey:@"still"];
        [self go:self.page];
    } else if (self.page == 1 && NSPointInRect(p, NSMakeRect(245, 274, 310, 52))) {
        if ((p.x >= 400) != [prefs boolForKey:@"old"]) yk_toggle(1);
    } else if (self.page == 3 && NSPointInRect(p, NSMakeRect(210, 216, 380, 144))) {
        yk_toggle((2 + (int)((p.y - 216) / 48)) % 4);
    }
}
@end

@implementation YKMenu
- (void)showSettings:(id)sender {
    if (!settings) {
        NSRect frame = NSMakeRect(0, 0, 660, 396);
        settings = [[NSWindow alloc] initWithContentRect:frame
            styleMask:NSWindowStyleMaskTitled | NSWindowStyleMaskClosable
            backing:NSBackingStoreBuffered defer:NO];
        settings.releasedWhenClosed = NO;
        settings.title = @"Sozlamalar";
        settings.delegate = self;
        settings.acceptsMouseMovedEvents = YES;
        YKSettings *view = [[YKSettings alloc] initWithFrame:frame];
        settings.contentView = view;
        [settings center];
    } else {
        YKSettings *view = (YKSettings *)settings.contentView;
        if (view.tab == 2) [view reloadApps];
        [view setNeedsDisplay:YES];
    }
    [NSApp activateIgnoringOtherApps:YES];
    [settings makeKeyAndOrderFront:nil];
    [settings makeFirstResponder:settings.contentView];
}

- (void)windowWillClose:(NSNotification *)note {
    if (note.object == welcome) {
        YKJourney *view = (YKJourney *)welcome.contentView;
        [view.animation invalidate];
        view.animation = nil;
        view.cachedRep = nil;
        yk_release_intro();
    } else if (note.object == settings) {
        YKSettings *view = (YKSettings *)settings.contentView;
        view.cachedRep = nil;
    }
}

- (BOOL)applicationShouldHandleReopen:(NSApplication *)app hasVisibleWindows:(BOOL)visible {
    if (welcome.visible) [welcome makeKeyAndOrderFront:nil];
    else [self showSettings:nil];
    return NO;
}
- (void)retryNow:(id)sender { if (checkPermission) checkPermission(); }
- (void)openAccessibility:(id)sender {
    [NSWorkspace.sharedWorkspace activateFileViewerSelectingURLs:@[NSBundle.mainBundle.bundleURL]];
    [NSWorkspace.sharedWorkspace openURL:[NSURL URLWithString:@"x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility"]];
}
- (void)menuWillOpen:(NSMenu *)menu {
    hidePopup();
    invalidateScopeCache(NO);
    refresh();
}
- (void)choose:(NSMenuItem *)sender {
    if ((NSUInteger)sender.tag < keys.count) { yk_toggle((int)sender.tag); return; }
    if ((NSUInteger)sender.tag == keys.count) {
        NSString *bundle = front();
        if (!bundle.length) return;
        toggleExceptionForBundle(bundle);
    } else [self intro];
}
- (void)intro {
    if (!welcome) {
        welcome = [[NSWindow alloc] initWithContentRect:NSMakeRect(0, 0, 800, 520)
            styleMask:NSWindowStyleMaskTitled | NSWindowStyleMaskClosable
            backing:NSBackingStoreBuffered defer:NO];
        welcome.releasedWhenClosed = NO;
        welcome.title = @"Yangi özbek klaviaturasi";
        welcome.delegate = self;
        YKJourney *view = [[YKJourney alloc] initWithFrame:NSMakeRect(0, 0, 800, 520)];
        welcome.contentView = view;
        trial = [[NSTextField alloc] initWithFrame:NSMakeRect(178, 272, 444, 34)];
        trial.font = [NSFont systemFontOfSize:23];
        trial.textColor = NSColor.whiteColor;
        trial.drawsBackground = NO;
        trial.bordered = NO;
        trial.focusRingType = NSFocusRingTypeNone;
        trial.hidden = YES;
        [view addSubview:trial];
        view.grant = [NSButton buttonWithTitle:@"Accessibility ruxsati…" target:self action:@selector(openAccessibility:)];
        view.grant.bordered = NO;
        view.grant.attributedTitle = [[NSAttributedString alloc] initWithString:@"Accessibility ruxsati →"
            attributes:@{NSForegroundColorAttributeName: NSColor.whiteColor,
                         NSFontAttributeName: [NSFont systemFontOfSize:14 weight:NSFontWeightMedium]}];
        view.grant.frame = NSMakeRect(462, 19, 204, 34);
        [view addSubview:view.grant];
        [welcome center];
    }
    [NSApp activateIgnoringOtherApps:YES];
    [welcome makeKeyAndOrderFront:nil];
    [(YKJourney *)welcome.contentView go:0];
}
@end

void yk_run(void *ctx, bool (*start)(void *)) {
    @autoreleasepool {
        [NSApplication sharedApplication];
        [NSApp setActivationPolicy:NSApplicationActivationPolicyAccessory];
        prefs = NSUserDefaults.standardUserDefaults;
        [prefs registerDefaults:@{@"power": @YES, @"suggest": @YES, @"model": @YES}];
        keys = @[@"power", @"old", @"suggest", @"model"];
        systemAX = AXUIElementCreateSystemWide();
        AXUIElementSetMessagingTimeout(systemAX, 0.04);
        axEnabledPids = [NSMutableSet new];
        controller = [YKMenu new];
        NSApp.delegate = controller;
        item = [NSStatusBar.systemStatusBar statusItemWithLength:NSVariableStatusItemLength];
        NSMenu *menu = [NSMenu new];
        menu.autoenablesItems = NO;
        menu.delegate = controller;
        for (NSString *title in @[@"Yoqilgan    Ctrl+Option+Y", @"Eski yozuv    Ctrl+Option+L", @"Takliflar", @"Model", @"Istisno", @"Birinçi söz…"]) {
            NSMenuItem *row = [menu addItemWithTitle:title action:@selector(choose:) keyEquivalent:@""];
            row.target = controller;
            row.tag = menu.numberOfItems - 1;
        }
        [menu addItemWithTitle:@"Sozlamalar…" action:@selector(showSettings:) keyEquivalent:@","].target = controller;
        reason = [menu addItemWithTitle:@"" action:NULL keyEquivalent:@""];
        hint = [menu addItemWithTitle:@"" action:NULL keyEquivalent:@""];
        reason.enabled = hint.enabled = NO;
        permission = [menu addItemWithTitle:@"" action:@selector(openAccessibility:) keyEquivalent:@""];
        permission.target = controller;
        retryItem = [menu addItemWithTitle:@"Hozir qayta tekşiriş" action:@selector(retryNow:) keyEquivalent:@""];
        retryItem.target = controller;
        [menu addItem:NSMenuItem.separatorItem];
        NSBundle *bundle = NSBundle.mainBundle;
        NSString *info = [NSString stringWithFormat:@"v%@ · %@", [bundle objectForInfoDictionaryKey:@"CFBundleShortVersionString"], bundle.bundlePath];
        [menu addItemWithTitle:info action:NULL keyEquivalent:@""].enabled = NO;
        [menu addItem:NSMenuItem.separatorItem];
        NSMenuItem *quit = [menu addItemWithTitle:@"Çiqiş" action:@selector(terminate:) keyEquivalent:@""];
        quit.target = NSApp;
        item.menu = menu;
        panel = [[NSPanel alloc] initWithContentRect:NSMakeRect(0, 0, 200, 40)
            styleMask:NSWindowStyleMaskBorderless | NSWindowStyleMaskNonactivatingPanel
            backing:NSBackingStoreBuffered defer:NO];
        panel.level = NSPopUpMenuWindowLevel;
        panel.ignoresMouseEvents = NO;
        panel.hidesOnDeactivate = NO;
        panel.collectionBehavior = NSWindowCollectionBehaviorCanJoinAllSpaces | NSWindowCollectionBehaviorFullScreenAuxiliary;
        strip = [YKPopupView new];
        [panel.contentView addSubview:strip];
        refresh();
        [NSNotificationCenter.defaultCenter addObserverForName:NSWindowDidResignKeyNotification object:nil queue:NSOperationQueue.mainQueue usingBlock:^(NSNotification *note) {
            if (note.object == welcome) {
                invalidateScopeCache(YES);
                hidePopup();
            }
        }];
        [NSWorkspace.sharedWorkspace.notificationCenter addObserverForName:NSWorkspaceDidActivateApplicationNotification object:nil queue:NSOperationQueue.mainQueue usingBlock:^(NSNotification *note) {
            NSRunningApplication *activated = note.userInfo[NSWorkspaceApplicationKey] ?: NSWorkspace.sharedWorkspace.frontmostApplication;
            enableWebAppAccessibility(activated);
            invalidateScopeCache(YES);
            hidePopup();
            refresh();
        }];
        [NSWorkspace.sharedWorkspace.notificationCenter addObserverForName:NSWorkspaceDidTerminateApplicationNotification object:nil queue:NSOperationQueue.mainQueue usingBlock:^(NSNotification *note) {
            NSRunningApplication *terminated = note.userInfo[NSWorkspaceApplicationKey];
            if (terminated && terminated.processIdentifier > 0) {
                [axEnabledPids removeObject:@(terminated.processIdentifier)];
            }
        }];
        [NSTimer scheduledTimerWithTimeInterval:0.2 repeats:YES block:^(NSTimer *timer) {
            if (!panel.visible) return;
            uint64_t before = generation;
            if (!yk_scope() || before != generation) {
                invalidateScopeCache(YES);
                hidePopup();
            }
        }];
        __block BOOL attached = NO;
        checkPermission = ^{
            BOOL allowed = AXIsProcessTrusted();
            if (allowed && !attached) attached = start(ctx);
            BOOL active = allowed && attached;
            if (trusted == allowed && ready == active) return;
            trusted = allowed;
            ready = active;
            NSLog(@"Yangi AX=%d tap=%d", trusted, ready);
            if (ready) {
                enableWebAppAccessibility(NSWorkspace.sharedWorkspace.frontmostApplication);
            }
            invalidateScopeCache(YES);
            refresh();
        };
        NSTimer *retry = [NSTimer scheduledTimerWithTimeInterval:1 repeats:YES block:^(NSTimer *timer) { checkPermission(); }];
        dispatch_async(dispatch_get_main_queue(), ^{
            checkPermission();
            if (![prefs boolForKey:@"introduced"] || [NSProcessInfo.processInfo.arguments containsObject:@"--intro"]) [controller intro];
            NSLog(@"Yangi status visible=%d window=%d icon=%d state=%@ AX=%d tap=%d", item.visible, item.button.window.visible, item.button.image.valid, item.button.toolTip, trusted, ready);
        });
        [NSApp run];
        [retry invalidate];
        checkPermission = nil;
    }
}
