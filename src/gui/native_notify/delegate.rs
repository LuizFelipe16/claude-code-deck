//! Foreground-presentation delegate for `UNUserNotificationCenter`.
//!
//! macOS suppresses notification banners for the application that is currently
//! in the foreground unless a `UNUserNotificationCenterDelegate` opts in via
//! `userNotificationCenter:willPresentNotification:withCompletionHandler:`. This
//! module defines such a delegate and a helper to install it on the center for
//! the lifetime of the process.

use std::sync::OnceLock;

use block2::DynBlock;
use objc2::rc::Retained;
use objc2::runtime::{NSObject, NSObjectProtocol, ProtocolObject};
use objc2::{AnyThread, define_class, msg_send};
use objc2_user_notifications::{
    UNNotification, UNNotificationPresentationOptions, UNUserNotificationCenter,
    UNUserNotificationCenterDelegate,
};

define_class!(
    /// Delegate that forces notifications to present while the app is foreground.
    ///
    /// Conforms to `UNUserNotificationCenterDelegate` and answers the
    /// `willPresent` callback with banner, list, and sound options so that
    /// notifications appear even when claude-deck is the active application.
    // SAFETY:
    // - `NSObject` has no subclassing requirements.
    // - This class does not implement `Drop`.
    #[unsafe(super(NSObject))]
    #[name = "ClaudeDeckForegroundDelegate"]
    #[ivars = ()]
    pub struct ForegroundDelegate;

    unsafe impl NSObjectProtocol for ForegroundDelegate {}

    unsafe impl UNUserNotificationCenterDelegate for ForegroundDelegate {
        /// Presents an incoming notification as a banner with sound.
        ///
        /// Invokes the framework completion handler with `Banner | List | Sound`
        /// so macOS shows the notification even while the app is foreground.
        #[unsafe(method(userNotificationCenter:willPresentNotification:withCompletionHandler:))]
        fn will_present(
            &self,
            _center: &UNUserNotificationCenter,
            _notification: &UNNotification,
            completion_handler: &DynBlock<dyn Fn(UNNotificationPresentationOptions)>,
        ) {
            let options = UNNotificationPresentationOptions::Banner
                | UNNotificationPresentationOptions::List
                | UNNotificationPresentationOptions::Sound;
            completion_handler.call((options,));
        }
    }
);

impl ForegroundDelegate {
    /// Allocates and initializes a new foreground delegate instance.
    fn new() -> Retained<Self> {
        let this = Self::alloc().set_ivars(());
        // SAFETY: `NSObject`'s `init` is always safe to call on a fresh
        // allocation of a subclass that adds no initialization requirements.
        unsafe { msg_send![super(this), init] }
    }
}

/// Holds the delegate so it outlives the call to `setDelegate`.
///
/// `setDelegate` does not retain its argument, so the delegate must be kept
/// alive for the process lifetime. A `OnceLock` stores it after the first
/// installation and is never cleared.
static DELEGATE: OnceLock<Retained<ForegroundDelegate>> = OnceLock::new();

/// Installs the foreground-presentation delegate on the given center.
///
/// Creates the delegate once, stores it in a process-lifetime `OnceLock`, and
/// registers it via `setDelegate`. Subsequent calls reuse the stored instance.
/// Must be called on the main thread.
pub(super) fn install(center: &UNUserNotificationCenter) {
    let delegate = DELEGATE.get_or_init(ForegroundDelegate::new);
    center.setDelegate(Some(ProtocolObject::from_ref(&**delegate)));
}
