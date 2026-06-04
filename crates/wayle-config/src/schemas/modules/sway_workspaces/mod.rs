//! Sway workspace switcher configuration.

use std::{collections::BTreeMap, ops::Deref};

use schemars::{JsonSchema, schema_for};
use serde::{Deserialize, Serialize};
use wayle_derive::wayle_config;

use super::{ActiveIndicator, DisplayMode, UrgentMode, WorkspaceStyle};
use crate::{
    ConfigProperty,
    docs::{ConfigGroup, GroupDefaults, ModuleInfo, ModuleInfoProvider},
    schemas::styling::{ColorValue, CssToken, ScaleFactor, Spacing},
};

/// Per-workspace icon and color overrides, keyed by workspace name.
///
/// Sway workspaces are identified by name (the string used in
/// `workspace "<name>"` commands). The name may be a number (`"1"`), a label
/// (`"web"`), or a combined form (`"1:web"`).
///
/// ## Examples
///
/// ```toml
/// [modules.sway-workspaces.workspace-map]
/// # Whole entry on one line with an inline table
/// "1" = { label = "Web", icon = "ld-globe-symbolic", color = "#4a90d9" }
/// "2" = { icon = "ld-terminal-symbolic" }
///
/// # Or spread an entry across its own subtable
/// [modules.sway-workspaces.workspace-map."3:code"]
/// label = "Code"
/// icon = "ld-code-symbolic"
/// color = "accent"
/// ```
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(transparent)]
#[schemars(transparent)]
pub struct SwayWorkspaceMap(BTreeMap<String, WorkspaceStyle>);

impl Deref for SwayWorkspaceMap {
    type Target = BTreeMap<String, WorkspaceStyle>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<'a> IntoIterator for &'a SwayWorkspaceMap {
    type Item = (&'a String, &'a WorkspaceStyle);
    type IntoIter = std::collections::btree_map::Iter<'a, String, WorkspaceStyle>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}

/// Sway workspace indicators with click-to-switch.
#[wayle_config(i18n_prefix = "settings-modules-sway-workspaces")]
pub struct SwayWorkspacesConfig {
    /// Minimum number of workspace buttons to display.
    ///
    /// When `0` (default), only active and occupied workspaces are shown.
    /// When `N`, at least `N` numerically-named workspaces (`"1"`..`"N"`) are
    /// always visible, with empty ones using `empty-color` styling.
    #[serde(rename = "min-workspace-count")]
    #[default(0)]
    pub min_workspace_count: ConfigProperty<u8>,

    /// Show only workspaces belonging to the bar's output.
    ///
    /// When `true` (default), each bar shows only its own output's workspaces.
    /// When `false`, all workspaces from all outputs are shown.
    #[serde(rename = "monitor-specific")]
    #[default(true)]
    pub monitor_specific: ConfigProperty<bool>,

    /// Pulse animation on workspaces with urgent windows.
    ///
    /// When a window requests attention (e.g. terminal bell, fullscreen toast),
    /// the workspace button pulses until you switch to it.
    #[serde(rename = "urgent-show")]
    #[default(true)]
    pub urgent_show: ConfigProperty<bool>,

    /// Where the urgent pulse is applied.
    ///
    /// - `workspace` (default): the whole button pulses
    /// - `application`: only the urgent app icon(s) pulse, falling back to
    ///   `workspace` when app icons are disabled
    #[serde(rename = "urgent-mode")]
    #[default(UrgentMode::Workspace)]
    pub urgent_mode: ConfigProperty<UrgentMode>,

    /// What identifies each workspace button.
    ///
    /// - `label` (default): show the workspace name
    /// - `icon`: show icon from `workspace-map` (falls back to label if unmapped)
    /// - `none`: show nothing — only app icons visible
    #[serde(rename = "display-mode")]
    #[default(DisplayMode::Label)]
    pub display_mode: ConfigProperty<DisplayMode>,

    /// Use the full workspace name even when it has a `"N:label"` form.
    ///
    /// When `false` (default), strip the leading number prefix so `"1:web"`
    /// displays as `"web"`. When `true`, show the raw name. Has no effect on
    /// workspaces whose name has no numeric prefix.
    #[serde(rename = "label-use-name")]
    #[default(false)]
    pub label_use_name: ConfigProperty<bool>,

    /// Text separator between workspace identity and app icons.
    ///
    /// Only shown when `display-mode` is not `none` and `app-icons-show` is
    /// enabled. Common values: `"|"`, `"·"`, `"-"`.
    #[serde(rename = "divider")]
    #[default(String::from(" "))]
    pub divider: ConfigProperty<String>,

    /// Show application icons for windows in each workspace.
    #[serde(rename = "app-icons-show")]
    #[default(false)]
    pub app_icons_show: ConfigProperty<bool>,

    /// Deduplicate application icons within a workspace.
    ///
    /// When `true`, shows only one icon per unique window class/`app_id`.
    /// When `false`, shows an icon for every window.
    #[serde(rename = "app-icons-dedupe")]
    #[default(true)]
    pub app_icons_dedupe: ConfigProperty<bool>,

    /// Fallback icon for applications not matched by `app-icon-map`.
    #[serde(rename = "app-icons-fallback")]
    #[default(String::from("ld-app-window-symbolic"))]
    pub app_icons_fallback: ConfigProperty<String>,

    /// Icon shown for empty workspaces when `app-icons-show` is enabled.
    #[serde(rename = "app-icons-empty")]
    #[default(String::from("tb-minus-symbolic"))]
    pub app_icons_empty: ConfigProperty<String>,

    /// Gap between app icons within a workspace button.
    #[serde(rename = "icon-gap")]
    #[default(Spacing::new(0.3))]
    pub icon_gap: ConfigProperty<Spacing>,

    /// Padding for workspace content along the bar direction.
    #[serde(rename = "workspace-padding")]
    #[default(Spacing::new(0.5))]
    pub workspace_padding: ConfigProperty<Spacing>,

    /// Scale multiplier for workspace icons. Range: 0.25-3.0.
    #[serde(rename = "icon-size")]
    #[default(ScaleFactor::default())]
    pub icon_size: ConfigProperty<ScaleFactor>,

    /// Scale multiplier for workspace labels and dividers. Range: 0.25-3.0.
    #[serde(rename = "label-size")]
    #[default(ScaleFactor::default())]
    pub label_size: ConfigProperty<ScaleFactor>,

    /// Workspaces to hide from the display.
    ///
    /// Glob patterns matched against the workspace's name. Examples:
    /// - `"scratch"` — hide the workspace named `scratch`
    /// - `"1?"` — hide workspaces `"10"`, `"11"`, …, `"19"`
    #[serde(rename = "workspace-ignore")]
    #[default(Vec::new())]
    pub workspace_ignore: ConfigProperty<Vec<String>>,

    /// Visual indicator for the active workspace.
    #[serde(rename = "active-indicator")]
    #[default(ActiveIndicator::Background)]
    pub active_indicator: ConfigProperty<ActiveIndicator>,

    /// Color for the active (focused) workspace.
    ///
    /// Applied to icons and labels. In `background` indicator mode, also used
    /// as the button background.
    #[serde(rename = "active-color")]
    #[default(ColorValue::Token(CssToken::Accent))]
    pub active_color: ConfigProperty<ColorValue>,

    /// Color for occupied workspaces (have windows but not focused).
    #[serde(rename = "occupied-color")]
    #[default(ColorValue::Token(CssToken::FgMuted))]
    pub occupied_color: ConfigProperty<ColorValue>,

    /// Color for empty workspaces and placeholder slots.
    #[serde(rename = "empty-color")]
    #[default(ColorValue::Token(CssToken::FgSubtle))]
    pub empty_color: ConfigProperty<ColorValue>,

    /// Background color for the workspaces container.
    #[serde(rename = "container-bg-color")]
    #[default(ColorValue::Token(CssToken::BgSurfaceElevated))]
    pub container_bg_color: ConfigProperty<ColorValue>,

    /// Display border around the workspaces container.
    #[serde(rename = "border-show")]
    #[default(false)]
    pub border_show: ConfigProperty<bool>,

    /// Border color for the workspaces container.
    #[serde(rename = "border-color")]
    #[default(ColorValue::Token(CssToken::BorderDefault))]
    pub border_color: ConfigProperty<ColorValue>,

    /// Per-workspace icon and color overrides, keyed by workspace name.
    ///
    /// ## Example
    ///
    /// ```toml
    /// [modules.sway-workspaces.workspace-map]
    /// "1" = { icon = "ld-globe-symbolic", color = "#4a90d9" }
    /// "2:term" = { icon = "ld-terminal-symbolic" }
    /// ```
    #[serde(rename = "workspace-map")]
    #[default(SwayWorkspaceMap::default())]
    pub workspace_map: ConfigProperty<SwayWorkspaceMap>,

    /// Application icon mapping with glob pattern support.
    ///
    /// Maps window class/`app_id` or title to symbolic icon names. Supports:
    /// - No prefix: matches window class/`app_id` (e.g. `"*firefox*"`)
    /// - `class:` prefix: explicit class match (e.g. `"class:org.mozilla.*"`)
    /// - `title:` prefix: matches window title (e.g. `"title:*YouTube*"`)
    ///
    /// User mappings are merged with built-in defaults for common applications.
    ///
    /// ## Example
    ///
    /// ```toml
    /// [modules.sway-workspaces.app-icon-map]
    /// "*firefox*" = "ld-globe-symbolic"
    /// "title:*YouTube*" = "ld-youtube-symbolic"
    /// ```
    #[serde(rename = "app-icon-map")]
    #[default(BTreeMap::new())]
    pub app_icon_map: ConfigProperty<BTreeMap<String, String>>,
}

impl ModuleInfoProvider for SwayWorkspacesConfig {
    fn module_info() -> ModuleInfo {
        ModuleInfo {
            name: String::from("sway-workspaces"),
            schema: || schema_for!(SwayWorkspacesConfig),
            layout_id: Some(String::from("sway-workspaces")),
            array_entry: false,
        }
    }

    fn groups() -> Vec<ConfigGroup> {
        GroupDefaults::standard()
    }
}

crate::register_module!(SwayWorkspacesConfig);
