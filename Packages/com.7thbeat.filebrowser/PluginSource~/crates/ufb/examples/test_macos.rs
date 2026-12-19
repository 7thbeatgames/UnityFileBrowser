#![cfg(target_os = "macos")]

use objc2::msg_send;
use objc2::runtime::AnyObject;
use objc2::{MainThreadMarker, MainThreadOnly, define_class, rc::Retained, sel};
use objc2_app_kit::{
    NSApplication, NSApplicationActivationPolicy, NSBackingStoreType, NSButton, NSWindow,
    NSWindowStyleMask,
};
use objc2_foundation::{NSObject, NSObjectProtocol, NSPoint, NSRect, NSSize, NSString};
use ufb::{Filter, Platform};

#[derive(Clone)]
struct Ivars {}

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[ivars = Ivars]
    struct ButtonActionTarget;

    impl ButtonActionTarget {
        #[unsafe(method(invoke:))]
        fn __invoke(&self, sender: &AnyObject) {
            self.pick();
        }
    }

    unsafe impl NSObjectProtocol for ButtonActionTarget {}
);

impl ButtonActionTarget {
    fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(Ivars {});
        unsafe { msg_send![super(this), init] }
    }

    fn pick(&self) {
        let platform = ufb::create_platform();
        let result = platform.open(&ufb::OpenOptions {
            filters: Some(vec![Filter {
                ext: vec!["adofai".to_string()],
                name: "ADOFAI".to_string(),
            }]),
            ..Default::default()
        });
        _ = dbg!(result);
    }
}

fn main() {
    let mtm = MainThreadMarker::new().unwrap();
    let app = NSApplication::sharedApplication(mtm);

    app.setActivationPolicy(NSApplicationActivationPolicy::Regular);
    app.activate();

    let window = unsafe {
        let win = NSWindow::alloc(mtm);
        NSWindow::initWithContentRect_styleMask_backing_defer(
            win,
            NSRect::new(NSPoint::new(100., 100.), NSSize::new(600., 400.)),
            NSWindowStyleMask::Closable | NSWindowStyleMask::Titled | NSWindowStyleMask::Resizable,
            NSBackingStoreType::Buffered,
            false,
        )
    };

    let button = NSButton::new(mtm);
    button.setTitle(&NSString::from_str("Open"));
    let target = ButtonActionTarget::new(mtm);
    unsafe {
        button.setTarget(Some(&target));
        button.setAction(Some(sel!(invoke:)));
    }

    window.setTitle(&NSString::from_str("hi"));
    window.makeKeyAndOrderFront(None);
    window.setContentView(Some(&button));

    app.run();
}
