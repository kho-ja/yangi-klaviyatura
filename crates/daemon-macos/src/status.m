#import <AppKit/AppKit.h>
#import <Carbon/Carbon.h>
#import <ApplicationServices/ApplicationServices.h>

static NSUserDefaults *prefs;
static NSStatusItem *item;
static NSMenuItem *permission, *reason, *hint, *retryItem;
static void (^checkPermission)(void);
static BOOL ready, trusted;
static NSPanel *panel;
static NSImageView *strip;
static uint64_t revision, displayed;
static NSWindow *welcome, *settings;
static NSTextField *trial;
static AXUIElementRef systemAX, previous;
static uint64_t generation = 1;
static NSArray<NSString *> *keys;

static NSString *front(void) {
    return NSWorkspace.sharedWorkspace.frontmostApplication.bundleIdentifier;
}
static BOOL excluded(void) {
    NSString *bundle = front();
    return bundle && [[prefs stringArrayForKey:@"exceptions"] containsObject:bundle];
}
static uint8_t preferenceBits(void) {
    uint8_t bits = ready ? 0 : 32;
    for (NSUInteger i=0;i<keys.count;i++) if ([prefs boolForKey:keys[i]]) bits |= 1<<i;
    return bits;
}
typedef NS_ENUM(NSUInteger, YKIcon) {
    YKActive, YKOff, YKOld, YKException, YKUnavailable, YKError, YKIconCount
};
extern void yk_icon(size_t, void (*)(const uint8_t *, size_t));
static NSImage *icons[YKIconCount];
static void loadIcon(const uint8_t *bytes, size_t count) {
    NSImage *image = [[NSImage alloc] initWithData:[NSData dataWithBytes:bytes length:count]];
    image.size = NSMakeSize(18,18);
    image.template = NO;
    item.button.image = image.valid ? image : nil;
}
static void setIcon(YKIcon icon, NSString *description) {
    if (!icons[icon]) {
        yk_icon(icon, loadIcon);
        icons[icon] = item.button.image;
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
    for (NSUInteger i=0; i<keys.count; ++i)
        [item.menu itemAtIndex:i].state = [prefs boolForKey:keys[i]];
    NSMenuItem *exception = [item.menu itemAtIndex:keys.count];
    exception.title = [NSString stringWithFormat:@"Istisno · %@", front() ?: @"—"];
    exception.state = excluded();
    exception.enabled = front().length > 0 && ![front() isEqual:NSBundle.mainBundle.bundleIdentifier];
}
void yk_toggle(int index) {
    NSString *key = keys[index];
    [prefs setBool:![prefs boolForKey:key] forKey:key];
    generation++;
    [panel orderOut:nil];
    refresh();
}

// Secure Event Input and unknown AX targets must pass through before Unicode extraction.
bool yk_ready(void) { return ready; }
uint64_t yk_scope(void) {
    if (!ready || IsSecureEventInputEnabled() || excluded() || ![prefs boolForKey:@"power"]) return 0;
    if (welcome.keyWindow && trial.currentEditor) {
        return (generation << 8) | 1 | ([prefs boolForKey:@"old"] ? 2 : 0) |
               ([prefs boolForKey:@"suggest"] ? 4 : 0) | ([prefs boolForKey:@"model"] ? 8 : 0);
    }
    if (NSApp.active) return 0;
    AXUIElementRef focus = NULL;
    if (AXUIElementCopyAttributeValue(systemAX,kAXFocusedUIElementAttribute,(CFTypeRef *)&focus) || !focus) return 0;
    if (!previous || !CFEqual(previous,focus)) {
        if (previous) CFRelease(previous);
        previous = (AXUIElementRef)CFRetain(focus);
        generation++;
    }
    AXUIElementSetMessagingTimeout(focus,0.04);
    CFTypeRef role = NULL, sub = NULL;
    AXError r = AXUIElementCopyAttributeValue(focus,kAXRoleAttribute,&role);
    AXError s = AXUIElementCopyAttributeValue(focus,kAXSubroleAttribute,&sub);
    BOOL ok = r == kAXErrorSuccess && role &&
        (CFEqual(role,kAXTextFieldRole) || CFEqual(role,kAXTextAreaRole) || CFEqual(role,kAXComboBoxRole)) &&
        ((s == kAXErrorSuccess && sub && !CFEqual(sub,kAXSecureTextFieldSubrole)) ||
         s == kAXErrorAttributeUnsupported || s == kAXErrorNoValue);
    if (role) CFRelease(role);
    if (sub) CFRelease(sub);
    CFRelease(focus);
    if (!ok) return 0;
    uint64_t result = generation << 8;
    for (NSUInteger i=0; i<keys.count; ++i)
        if ([prefs boolForKey:keys[i]]) result |= 1ULL << i;
    return result;
}
extern bool yk_popup_frame(const char *, uint8_t, uint8_t *, size_t);
static void showPopup(NSString *words) {
    NSRect frame = NSScreen.mainScreen.visibleFrame;
    NSInteger width = 282, height = 10 + 38 * [words componentsSeparatedByString:@"     "].count;
    NSInteger scale = NSScreen.mainScreen.backingScaleFactor >= 2 ? 2 : 1;
    NSBitmapImageRep *rep = [[NSBitmapImageRep alloc] initWithBitmapDataPlanes:NULL
        pixelsWide:width*scale pixelsHigh:height*scale bitsPerSample:8 samplesPerPixel:3 hasAlpha:NO
        isPlanar:NO colorSpaceName:NSDeviceRGBColorSpace bytesPerRow:width*scale*3 bitsPerPixel:24];
    if (!rep || !yk_popup_frame(words.UTF8String,scale,rep.bitmapData,width*height*scale*scale*3)) {
        [panel orderOut:nil]; return;
    }
    NSImage *image = [[NSImage alloc] initWithSize:NSMakeSize(width,height)];
    [image addRepresentation:rep];
    strip.image = image;
    NSPoint point = NSMakePoint(NSMidX(frame)-width/2,NSMinY(frame)+48);
    CFTypeRef range = NULL, bounds = NULL;
    CGRect caret;
    if (welcome.keyWindow && trial.currentEditor) {
        NSTextView *editor = (NSTextView *)trial.currentEditor;
        NSRect r = [editor firstRectForCharacterRange:editor.selectedRange actualRange:NULL];
        point = NSMakePoint(r.origin.x,NSMinY(r)-height-5);
        if (point.y < NSMinY(frame)) point.y = NSMaxY(r)+5;
    } else if (previous && !AXUIElementCopyAttributeValue(previous,kAXSelectedTextRangeAttribute,&range) && range &&
        !AXUIElementCopyParameterizedAttributeValue(previous,kAXBoundsForRangeParameterizedAttribute,range,&bounds) &&
        bounds && CFGetTypeID(bounds)==AXValueGetTypeID() &&
        AXValueGetValue((AXValueRef)bounds,kAXValueTypeCGRect,&caret) && caret.size.height>0) {
        point.x = MIN(MAX(NSMinX(frame),caret.origin.x),NSMaxX(frame)-width);
        CGFloat bottom = NSMaxY(NSScreen.screens.firstObject.frame)-CGRectGetMaxY(caret);
        point.y = bottom-height-5;
        if (point.y < NSMinY(frame)) point.y = bottom+caret.size.height+5;
    }
    if (range) CFRelease(range);
    if (bounds) CFRelease(bounds);
    point.x = MIN(MAX(NSMinX(frame),point.x),NSMaxX(frame)-width);
    point.y = MIN(MAX(NSMinY(frame),point.y),NSMaxY(frame)-height);
    [panel setFrame:NSMakeRect(point.x,point.y,width,height) display:YES];
    strip.frame = NSMakeRect(0,0,width,height);
    [panel orderFrontRegardless];
}
bool yk_popup_visible(void) { return displayed == revision && panel.visible; }
void yk_show(const char *text) {
    uint64_t seq = ++revision, scope = generation;
    if (!text || !*text || IsSecureEventInputEnabled()) { [panel orderOut:nil]; return; }
    NSString *words = [NSString stringWithUTF8String:text];
    dispatch_async(dispatch_get_main_queue(), ^{
        if (seq != revision || scope != generation) return;
        if (!yk_scope() || scope != generation) { [panel orderOut:nil]; return; }
        showPopup(words);
        if (panel.visible) displayed = seq;
    });
}
extern void yk_settings_frame(uint8_t, uint8_t, uint8_t *, size_t);
@interface YKSettings : NSView
@property BOOL writing;
@end
@implementation YKSettings
- (BOOL)isFlipped { return YES; }
- (void)drawRect:(NSRect)rect {
    NSInteger scale = self.window.backingScaleFactor >= 2 ? 2 : 1;
    NSInteger w = 660*scale, h = 396*scale;
    NSBitmapImageRep *rep = [[NSBitmapImageRep alloc] initWithBitmapDataPlanes:NULL
        pixelsWide:w pixelsHigh:h bitsPerSample:8 samplesPerPixel:3 hasAlpha:NO
        isPlanar:NO colorSpaceName:NSDeviceRGBColorSpace bytesPerRow:w*3 bitsPerPixel:24];
    if (!rep) return;
    uint8_t bits = preferenceBits() | (self.writing ? 16 : 0);
    yk_settings_frame(bits,scale,rep.bitmapData,w*h*3);
    [rep drawInRect:self.bounds fromRect:NSZeroRect operation:NSCompositingOperationCopy
        fraction:1 respectFlipped:YES hints:nil];
}
- (void)mouseDown:(NSEvent *)event {
    NSPoint p = [self convertPoint:event.locationInWindow fromView:nil];
    if (p.x>=12 && p.x<174 && p.y>=83 && p.y<175 && ((int)p.y-83)%46<40) {
        self.writing = p.y>=129;
        [self setNeedsDisplay:YES];
    } else if (p.x>=194 && p.x<652 && p.y>=76 && p.y<220 && ((int)p.y-76)%72<70) {
        yk_toggle((self.writing ? 2 : 0) + (p.y>=148));
    }
}
@end
extern void yk_journey_frame(uint8_t, uint32_t, uint8_t, uint8_t, uint8_t *, size_t);
@interface YKJourney : NSView
@property NSInteger page;
@property NSTimeInterval began;
@property NSTimer *animation;
@property NSButton *grant;
- (void)go:(NSInteger)page;
@end
@implementation YKJourney
- (BOOL)isFlipped { return YES; }
- (BOOL)acceptsFirstResponder { return YES; }
- (void)go:(NSInteger)page {
    generation++;
    [panel orderOut:nil];
    [self.animation invalidate];
    if (page > 4) {
        [prefs setBool:YES forKey:@"introduced"];
        [welcome close];
        [trial setStringValue:@""];
        return;
    }
    self.page = MAX(0,page);
    self.began = NSProcessInfo.processInfo.systemUptime;
    trial.hidden = page != 2;
    [welcome makeFirstResponder:page == 2 ? (NSResponder *)trial : self];
    [self setNeedsDisplay:YES];
    if (page == 2 || page == 3 || [prefs boolForKey:@"still"] ||
        NSWorkspace.sharedWorkspace.accessibilityDisplayShouldReduceMotion) return;
    self.animation = [NSTimer scheduledTimerWithTimeInterval:1.0/30 repeats:YES block:^(NSTimer *timer){
        NSTimeInterval elapsed = NSProcessInfo.processInfo.systemUptime - self.began;
        if (!welcome.visible || elapsed >= (self.page == 4 ? 1.9 : 1.15)) [timer invalidate];
        [self setNeedsDisplay:YES];
    }];
}
- (void)drawRect:(NSRect)rect {
    self.grant.hidden = ready;
    NSInteger scale = self.window.backingScaleFactor >= 2 ? 2 : 1;
    NSInteger w = 800*scale, h = 520*scale;
    NSBitmapImageRep *rep = [[NSBitmapImageRep alloc] initWithBitmapDataPlanes:NULL
        pixelsWide:w pixelsHigh:h bitsPerSample:8 samplesPerPixel:3 hasAlpha:NO
        isPlanar:NO colorSpaceName:NSDeviceRGBColorSpace bytesPerRow:w*3 bitsPerPixel:24];
    if (!rep) return;
    uint8_t bits = preferenceBits();
    BOOL still = [prefs boolForKey:@"still"] || NSWorkspace.sharedWorkspace.accessibilityDisplayShouldReduceMotion;
    uint32_t tick = still ? 2000 : MIN(3000,(NSProcessInfo.processInfo.systemUptime-self.began)*1000);
    yk_journey_frame(self.page,tick,bits | (still ? 64 : 0),scale,rep.bitmapData,w*h*3);
    [rep drawInRect:self.bounds fromRect:NSZeroRect operation:NSCompositingOperationCopy
        fraction:1 respectFlipped:YES hints:nil];
}
- (void)keyDown:(NSEvent *)event {
    if (event.keyCode == 36 || event.keyCode == 124) [self go:self.page+1];
    else if (event.keyCode == 123) [self go:self.page-1];
    else [super keyDown:event];
}
- (void)mouseDown:(NSEvent *)event {
    NSPoint p = [self convertPoint:event.locationInWindow fromView:nil];
    if (NSPointInRect(p,NSMakeRect(602,438,164,52))) [self go:self.page+1];
    else if (NSPointInRect(p,NSMakeRect(24,438,142,52))) [self go:self.page-1];
    else if (NSPointInRect(p,NSMakeRect(680,18,36,36))) {
        [prefs setBool:![prefs boolForKey:@"still"] forKey:@"still"];
        [self go:self.page];
    } else if (self.page==1 && NSPointInRect(p,NSMakeRect(245,274,310,52))) {
        if ((p.x>=400) != [prefs boolForKey:@"old"]) yk_toggle(1);
    } else if (self.page==3 && NSPointInRect(p,NSMakeRect(210,216,380,144))) {
        yk_toggle((2+(int)((p.y-216)/48))%4);
    }
}
@end
@interface YKMenu : NSObject <NSMenuDelegate, NSApplicationDelegate>
@end
@implementation YKMenu
- (void)showSettings:(id)sender {

    if (!settings) {
        NSRect frame = NSMakeRect(0,0,660,396);
        settings = [[NSWindow alloc] initWithContentRect:frame
            styleMask:NSWindowStyleMaskTitled|NSWindowStyleMaskClosable backing:NSBackingStoreBuffered defer:NO];
        settings.releasedWhenClosed = NO;
        settings.title = @"Sozlamalar";
        settings.contentView = [[YKSettings alloc] initWithFrame:frame];
        NSButton *apps = [NSButton buttonWithTitle:@"Ilova istisnolari…" target:self action:@selector(exceptions:)];
        apps.frame = NSMakeRect(204,244,196,34);
        [settings.contentView addSubview:apps];
        NSButton *help = [NSButton buttonWithTitle:@"Birinçi söz…" target:self action:@selector(replay:)];
        help.frame = NSMakeRect(414,244,180,34);
        [settings.contentView addSubview:help];
        [settings center];
    }
    [NSApp activateIgnoringOtherApps:YES];
    [settings makeKeyAndOrderFront:nil];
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
- (void)menuWillOpen:(NSMenu *)menu { refresh(); }
- (void)choose:(NSMenuItem *)sender {
    if (sender.tag < keys.count) { yk_toggle((int)sender.tag); return; }
    if (sender.tag == keys.count) {
        NSString *bundle = front();
        if (!bundle.length) return;
        sender.representedObject = bundle;
        [self changeException:sender];
    } else [self intro];
}
- (void)replay:(id)sender { [self intro]; }
- (void)exceptions:(NSButton *)sender {
    NSMenu *list = [NSMenu new];
    NSMutableSet *apps = [NSMutableSet setWithArray:[prefs stringArrayForKey:@"exceptions"] ?: @[]];
    for (NSRunningApplication *app in NSWorkspace.sharedWorkspace.runningApplications)
        if (app.activationPolicy == NSApplicationActivationPolicyRegular && app.bundleIdentifier)
            [apps addObject:app.bundleIdentifier];
    [apps removeObject:NSBundle.mainBundle.bundleIdentifier];
    for (NSString *bundle in [apps.allObjects sortedArrayUsingSelector:@selector(localizedCaseInsensitiveCompare:)]) {
        NSMenuItem *row = [list addItemWithTitle:bundle action:@selector(changeException:) keyEquivalent:@""];
        row.target = self;
        row.representedObject = bundle;
        row.state = [[prefs stringArrayForKey:@"exceptions"] containsObject:bundle];
    }
    [list popUpMenuPositioningItem:nil atLocation:NSMakePoint(0,sender.bounds.size.height) inView:sender];
}
- (void)changeException:(NSMenuItem *)sender {
    NSString *bundle = sender.representedObject;
    NSMutableArray *apps = [[prefs stringArrayForKey:@"exceptions"] mutableCopy] ?: [NSMutableArray array];
    if ([apps containsObject:bundle]) [apps removeObject:bundle]; else [apps addObject:bundle];
    [prefs setObject:apps forKey:@"exceptions"];
    generation++;
    [panel orderOut:nil];
    refresh();
}
- (void)intro {
    if (!welcome) {
        welcome = [[NSWindow alloc] initWithContentRect:NSMakeRect(0,0,800,520)
            styleMask:NSWindowStyleMaskTitled|NSWindowStyleMaskClosable backing:NSBackingStoreBuffered defer:NO];
        welcome.releasedWhenClosed = NO;
        welcome.title = @"Yangi özbek klaviaturasi";
        YKJourney *view = [[YKJourney alloc] initWithFrame:NSMakeRect(0,0,800,520)];
        welcome.contentView = view;
        trial = [[NSTextField alloc] initWithFrame:NSMakeRect(178,272,444,34)];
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
        view.grant.frame = NSMakeRect(462,19,204,34);
        [view addSubview:view.grant];
        [welcome center];
    }
    [NSApp activateIgnoringOtherApps:YES];
    [welcome makeKeyAndOrderFront:nil];
    [(YKJourney *)welcome.contentView go:0];
}
@end
static YKMenu *controller;
void yk_run(void *ctx, bool (*start)(void *)) {
    @autoreleasepool {
        [NSApplication sharedApplication];
        [NSApp setActivationPolicy:NSApplicationActivationPolicyAccessory];
        prefs = NSUserDefaults.standardUserDefaults;
        [prefs registerDefaults:@{@"power":@YES,@"suggest":@YES,@"model":@YES}];
        keys = @[@"power",@"old",@"suggest",@"model"];
        systemAX = AXUIElementCreateSystemWide();
        AXUIElementSetMessagingTimeout(systemAX,0.04);
        controller = [YKMenu new];
        NSApp.delegate = controller;
        item = [NSStatusBar.systemStatusBar statusItemWithLength:NSVariableStatusItemLength];
        NSMenu *menu = [NSMenu new];
        menu.autoenablesItems = NO;
        menu.delegate = controller;
        for (NSString *title in @[@"Yoqilgan    ⌃⌥Y",@"Eski yozuv    ⌃⌥L",@"Takliflar",@"Model",@"Istisno",@"Birinçi söz…"]) {
            NSMenuItem *row = [menu addItemWithTitle:title action:@selector(choose:) keyEquivalent:@""];
            row.target = controller;
            row.tag = menu.numberOfItems-1;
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
        panel = [[NSPanel alloc] initWithContentRect:NSMakeRect(0,0,200,40)
            styleMask:NSWindowStyleMaskBorderless|NSWindowStyleMaskNonactivatingPanel
            backing:NSBackingStoreBuffered defer:NO];
        panel.level = NSPopUpMenuWindowLevel;
        panel.ignoresMouseEvents = YES;
        panel.hidesOnDeactivate = NO;
        panel.collectionBehavior = NSWindowCollectionBehaviorCanJoinAllSpaces|NSWindowCollectionBehaviorFullScreenAuxiliary;
        strip = [NSImageView new];
        [panel.contentView addSubview:strip];
        refresh();
        [NSNotificationCenter.defaultCenter addObserverForName:NSWindowDidResignKeyNotification object:nil queue:NSOperationQueue.mainQueue usingBlock:^(NSNotification *note){
            if (note.object == welcome) {
                generation++;
                [panel orderOut:nil];
            }
        }];
        [NSWorkspace.sharedWorkspace.notificationCenter addObserverForName:NSWorkspaceDidActivateApplicationNotification object:nil queue:NSOperationQueue.mainQueue usingBlock:^(NSNotification *note){
            generation++;
            [panel orderOut:nil];
            refresh();
        }];
        [NSTimer scheduledTimerWithTimeInterval:0.2 repeats:YES block:^(NSTimer *timer){
            if (!panel.visible) return;
            uint64_t before = generation;
            if (!yk_scope() || before != generation) {
                generation++;
                [panel orderOut:nil];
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
            generation++;
            refresh();
        };
        NSTimer *retry = [NSTimer scheduledTimerWithTimeInterval:1 repeats:YES block:^(NSTimer *timer){ checkPermission(); }];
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
