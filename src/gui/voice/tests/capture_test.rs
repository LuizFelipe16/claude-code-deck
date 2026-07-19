use crate::gui::voice::capture::peak_level;

/// An empty sample slice has no signal, so the peak is zero.
#[test]
fn empty_slice_peaks_at_zero() {
    assert_eq!(peak_level(&[]), 0.0);
}

/// The peak is the largest absolute sample, ignoring sign.
#[test]
fn peak_is_largest_absolute_sample() {
    assert_eq!(peak_level(&[0.1, -0.8, 0.3, -0.2]), 0.8);
}

/// A single sample's absolute value is its own peak.
#[test]
fn single_sample_is_its_own_peak() {
    assert_eq!(peak_level(&[-0.42]), 0.42);
}

/// All-zero silence peaks at zero.
#[test]
fn silence_peaks_at_zero() {
    assert_eq!(peak_level(&[0.0, 0.0, 0.0]), 0.0);
}
