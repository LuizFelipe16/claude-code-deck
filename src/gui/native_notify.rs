use std::panic::catch_unwind;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};

use objc2::rc::Retained;
use objc2_foundation::NSString;
use objc2_user_notifications::{
    UNAuthorizationOptions, UNMutableNotificationContent, UNNotificationRequest,
    UNNotificationSound, UNUserNotificationCenter,
};

mod delegate;
#[cfg(test)]
mod tests;

/// Supplies unique identifiers for each posted notification request.
///
/// `UNNotificationRequest` needs a unique identifier; reusing one replaces the
/// previous notification. An incrementing counter avoids `Date`/random APIs
/// that may be unavailable, while still guaranteeing uniqueness per process.
static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

/// Returns whether `exe_path` sits inside a real macOS `.app` bundle.
///
/// `UNUserNotificationCenter.currentNotificationCenter` throws an
/// Objective-C exception — not a Rust panic — when the process has no
/// bundle backing it, so `catch_unwind` around that call cannot stop the
/// crash. Checking the executable's path shape ahead of time (the layout
/// `scripts/bundle.sh` produces: `<Name>.app/Contents/MacOS/<binary>`) lets
/// callers skip the call entirely for a bare `cargo install`/`cargo run`
/// binary instead of relying on an unwind that never happens.
///
/// # Arguments
///
/// * `exe_path` - The current process's executable path.
///
/// # Returns
///
/// `true` when `exe_path` is under `<Name>.app/Contents/MacOS/`.
pub(super) fn looks_bundled(exe_path: &Path) -> bool {
    let mut components = exe_path.components();
    components.next_back();
    let is_macos = components
        .next_back()
        .is_some_and(|c| c.as_os_str() == "MacOS");
    let is_contents = components
        .next_back()
        .is_some_and(|c| c.as_os_str() == "Contents");
    let is_app = components
        .next_back()
        .and_then(|c| c.as_os_str().to_str())
        .is_some_and(|name| name.ends_with(".app"));
    is_macos && is_contents && is_app
}

/// Returns the shared notification center, or `None` when unavailable.
///
/// Skips the call entirely when the process isn't running from inside a
/// `.app` bundle (see [`looks_bundled`]); `catch_unwind` remains as
/// defense-in-depth for any other failure the framework can raise.
fn center() -> Option<Retained<UNUserNotificationCenter>> {
    let bundled = std::env::current_exe()
        .ok()
        .is_some_and(|exe| looks_bundled(&exe));
    if !bundled {
        return None;
    }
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
