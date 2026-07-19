use crate::gui::voice::permission::{Authorization, PermissionState, combine};

/// Both authorized means ready to record.
#[test]
fn ready_when_both_authorized() {
    assert_eq!(
        combine(Authorization::Authorized, Authorization::Authorized),
        PermissionState::Ready
    );
}

/// A denied microphone blocks recording, even with speech authorized.
#[test]
fn denied_when_mic_denied() {
    assert_eq!(
        combine(Authorization::Denied, Authorization::Authorized),
        PermissionState::Denied
    );
}

/// A restricted speech recognizer counts the same as denied.
#[test]
fn denied_when_speech_restricted() {
    assert_eq!(
        combine(Authorization::Authorized, Authorization::Restricted),
        PermissionState::Denied
    );
}

/// Neither denied, but one not yet asked, is undetermined (not ready, not denied).
#[test]
fn undetermined_when_one_not_yet_asked() {
    assert_eq!(
        combine(Authorization::NotDetermined, Authorization::Authorized),
        PermissionState::Undetermined
    );
    assert_eq!(
        combine(Authorization::Authorized, Authorization::NotDetermined),
        PermissionState::Undetermined
    );
}

/// A denial takes priority over the other side being merely undetermined.
#[test]
fn denied_takes_priority_over_not_determined() {
    assert_eq!(
        combine(Authorization::Denied, Authorization::NotDetermined),
        PermissionState::Denied
    );
}
