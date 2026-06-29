use std::panic::catch_unwind;
use std::sync::atomic::{AtomicUsize, Ordering};

use objc2::rc::Retained;
use objc2_foundation::NSString;
use objc2_user_notifications::{
    UNAuthorizationOptions, UNMutableNotificationContent, UNNotificationRequest,
    UNNotificationSound, UNUserNotificationCenter,
};

mod delegate;

/// Supplies unique identifiers for each posted notification request.
///
/// `UNNotificationRequest` needs a unique identifier; reusing one replaces the
/// previous notification. An incrementing counter avoids `Date`/random APIs
/// that may be unavailable, while still guaranteeing uniqueness per process.
static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

/// Returns the shared notification center, or `None` when unavailable.
///
/// `currentNotificationCenter` panics when the process is not a registered
/// app bundle. The bundled app is the happy path, but this guards the
/// unbundled case (tests, dev runs) so a failure is a silent no-op rather
/// than a crash.
fn center() -> Option<Retained<UNUserNotificationCenter>> {
    catch_unwind(UNUserNotificationCenter::currentNotificationCenter).ok()
}

/// Initializes notifications: installs the foreground delegate and authorizes.
///
/// Registers a `UNUserNotificationCenterDelegate` so banners present even when
/// claude-deck is the foreground app, then requests alert-and-sound permission
/// fire-and-forget. Runs once on the main thread. Safe to call when unbundled;
/// the work is skipped if no notification center is available.
pub(super) fn init() {
    let Some(center) = center() else {
        return;
    };
    delegate::install(&center);
    let options = UNAuthorizationOptions::Alert | UNAuthorizationOptions::Sound;
    center.requestAuthorizationWithOptions_completionHandler(
        options,
        &block2::RcBlock::new(|_, _| {}),
    );
}

/// Posts a native notification as the claude-deck app.
///
/// macOS shows the posting app's icon automatically, so no icon is supplied.
/// The notification is delivered immediately (no trigger) with the default
/// sound. `content_image` is accepted for API compatibility but ignored, as
/// `UserNotifications` attachments are not used here.
///
/// # Arguments
///
/// * `title` - Notification title (the session title).
/// * `subtitle` - Short event label, e.g. "needs input".
/// * `body` - Notification body text.
/// * `content_image` - Ignored; retained for caller compatibility.
pub(super) fn send(title: &str, subtitle: &str, body: &str, content_image: Option<&str>) {
    let _ = content_image;
    let Some(center) = center() else {
        return;
    };

    let content = UNMutableNotificationContent::new();
    content.setTitle(&NSString::from_str(title));
    content.setSubtitle(&NSString::from_str(subtitle));
    content.setBody(&NSString::from_str(body));
    content.setSound(Some(&UNNotificationSound::defaultSound()));

    let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
    let identifier = NSString::from_str(&format!("claude-deck-{id}"));
    let request =
        UNNotificationRequest::requestWithIdentifier_content_trigger(&identifier, &content, None);

    center.addNotificationRequest_withCompletionHandler(&request, None);
}
