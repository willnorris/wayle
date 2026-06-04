//! Sway-specific helpers for label formatting, CSS class generation, and
//! filtering helpers.

use glob::Pattern;
use wayle_config::schemas::modules::DisplayMode;

/// CSS state class for a workspace button.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum WorkspaceState {
    /// Currently focused.
    Active,
    /// Has windows but not focused.
    Occupied,
    /// No windows.
    Empty,
}

impl WorkspaceState {
    pub(crate) fn css_class(self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Occupied => "occupied",
            Self::Empty => "empty",
        }
    }
}

/// CSS class targeting a specific workspace by stable id.
pub(crate) fn workspace_id_css_class(id: i64) -> String {
    if id < 0 {
        format!("workspace-id-neg{}", id.unsigned_abs())
    } else {
        format!("workspace-id-{id}")
    }
}

/// CSS class targeting a specific workspace by name (slug-form).
pub(crate) fn workspace_name_css_class(name: &str) -> String {
    let mut slug = String::with_capacity(name.len() + 16);
    slug.push_str("workspace-name-");
    for ch in name.chars() {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch.to_ascii_lowercase());
        } else {
            slug.push('-');
        }
    }
    slug
}

/// Matches workspace name against any glob pattern in the ignore list.
pub(crate) fn matches_ignore_patterns(name: &str, patterns: &[String]) -> bool {
    if patterns.is_empty() {
        return false;
    }
    for pattern in patterns {
        if let Ok(glob) = Pattern::new(pattern)
            && glob.matches(name)
        {
            return true;
        }
    }
    false
}

/// Classifies a workspace's state from `is_active` and the window count.
pub(crate) fn determine_workspace_state(is_active: bool, windows: u16) -> WorkspaceState {
    if is_active {
        WorkspaceState::Active
    } else if windows > 0 {
        WorkspaceState::Occupied
    } else {
        WorkspaceState::Empty
    }
}

/// Always-applied CSS classes for a workspace button.
pub(crate) fn compute_static_css_classes(
    indicator_class: &'static str,
    is_vertical: bool,
) -> Vec<&'static str> {
    let mut classes = vec!["workspace", indicator_class];
    if is_vertical {
        classes.push("vertical");
    }
    classes
}

/// Combines static, id-, state-, and urgency-derived CSS classes.
pub(crate) fn collect_button_css_classes<'a>(
    static_classes: &[&'a str],
    css_id_class: &'a str,
    css_name_class: &'a str,
    state: WorkspaceState,
    is_urgent: bool,
) -> Vec<&'a str> {
    let mut classes: Vec<&str> = static_classes.to_vec();
    classes.push(css_id_class);
    classes.push(css_name_class);
    classes.push(state.css_class());
    if is_urgent {
        classes.push("urgent");
    }
    classes
}

/// Whether to render the divider widget between identity and (future) app
/// icons.
pub(crate) fn should_show_divider(
    show_app_icons: bool,
    divider: &str,
    display_mode: DisplayMode,
) -> bool {
    show_app_icons && !divider.is_empty() && display_mode != DisplayMode::None
}

/// Strips the leading `"N:"` prefix from a Sway workspace name when
/// `label_use_name` is false. Returns the unmodified name otherwise.
///
/// `"1:web"` with `use_name = false` → `"web"` (display the label)
/// `"1:web"` with `use_name = true` → `"1:web"` (display the whole name)
/// `"web"` (no numeric prefix) → `"web"` either way
/// `"1"` (pure numeric) → `"1"` either way
pub(crate) fn format_workspace_label(name: &str, use_name: bool) -> String {
    if use_name {
        return name.to_string();
    }
    if let Some((prefix, suffix)) = name.split_once(':')
        && !suffix.is_empty()
        && prefix.parse::<i32>().is_ok()
    {
        return suffix.to_string();
    }
    name.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn label_strips_numeric_prefix_by_default() {
        assert_eq!(format_workspace_label("1:web", false), "web");
        assert_eq!(format_workspace_label("1", false), "1");
        assert_eq!(format_workspace_label("web", false), "web");
    }

    #[test]
    fn label_preserves_full_name_when_requested() {
        assert_eq!(format_workspace_label("1:web", true), "1:web");
    }

    #[test]
    fn label_keeps_name_with_non_numeric_prefix() {
        assert_eq!(format_workspace_label("foo:bar", false), "foo:bar");
    }

    #[test]
    fn ignore_pattern_matches_exact() {
        let patterns = vec!["scratch".into()];
        assert!(matches_ignore_patterns("scratch", &patterns));
        assert!(!matches_ignore_patterns("web", &patterns));
    }

    #[test]
    fn ignore_pattern_matches_glob() {
        let patterns = vec!["1?".into()];
        assert!(matches_ignore_patterns("10", &patterns));
        assert!(matches_ignore_patterns("19", &patterns));
        assert!(!matches_ignore_patterns("1", &patterns));
    }

    #[test]
    fn determine_state_priority() {
        assert_eq!(determine_workspace_state(true, 0), WorkspaceState::Active);
        assert_eq!(determine_workspace_state(true, 5), WorkspaceState::Active);
        assert_eq!(
            determine_workspace_state(false, 3),
            WorkspaceState::Occupied
        );
        assert_eq!(determine_workspace_state(false, 0), WorkspaceState::Empty);
    }
}
