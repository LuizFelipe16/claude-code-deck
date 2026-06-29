/// Converts a display name into a kebab-case id slug.
///
/// Lowercases, maps every non-alphanumeric run to a single `-`, and trims
/// leading and trailing dashes.
///
/// # Arguments
///
/// * `name` - Display name to slugify.
///
/// # Returns
///
/// The slug, empty when the name has no alphanumeric characters.
pub(super) fn slugify(name: &str) -> String {
    let mut slug = String::new();
    for c in name.to_lowercase().chars() {
        if c.is_alphanumeric() {
            slug.push(c);
        } else if !slug.is_empty() && !slug.ends_with('-') {
            slug.push('-');
        }
    }
    slug.trim_end_matches('-').to_string()
}
