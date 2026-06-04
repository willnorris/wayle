//! Workspace list filtering rules.
//!
//! Sway's filter is simpler than Hyprland's: no special workspaces, no
//! workspace-rules pre-assignments, no relative numbering. The rules are:
//!
//! - drop workspaces matching `workspace-ignore`
//! - drop workspaces from other outputs when `monitor-specific = true`
//! - sort by `num` ascending, with `-1` (purely-named) workspaces at the end
//!   in name order
//! - if `min-workspace-count > 0`, ensure numbered workspaces `1..=N` are
//!   present as empty placeholders (unless ignored or pinned to another
//!   output)

use std::collections::HashSet;

use super::helpers::matches_ignore_patterns;

#[derive(Debug, Clone)]
pub(crate) struct WorkspaceData {
    pub id: i64,
    pub num: i32,
    pub name: String,
    pub output: String,
    pub windows: u16,
    pub urgent: bool,
}

#[derive(Debug, Clone)]
pub(crate) struct FilterContext<'a> {
    pub monitor_specific: bool,
    pub min_workspace_count: u8,
    pub bar_monitor: Option<&'a str>,
    pub ignore_patterns: &'a [String],
}

/// A workspace that survived filtering, ready for button rendering.
#[derive(Debug, Clone)]
pub(crate) struct FilteredWorkspace {
    pub id: i64,
    pub num: i32,
    pub name: String,
    pub windows: u16,
    pub urgent: bool,
    /// `true` when this entry was synthesised because of `min-workspace-count`
    /// and the workspace doesn't exist in Sway yet.
    pub is_placeholder: bool,
}

pub(crate) fn filter_workspaces(
    workspaces: &[WorkspaceData],
    ctx: &FilterContext<'_>,
) -> Vec<FilteredWorkspace> {
    let mut filtered: Vec<FilteredWorkspace> = workspaces
        .iter()
        .filter(|workspace| should_include_workspace(workspace, ctx))
        .map(|workspace| FilteredWorkspace {
            id: workspace.id,
            num: workspace.num,
            name: workspace.name.clone(),
            windows: workspace.windows,
            urgent: workspace.urgent,
            is_placeholder: false,
        })
        .collect();

    if ctx.min_workspace_count > 0 {
        add_placeholder_workspaces(&mut filtered, ctx);
    }

    sort_workspaces(&mut filtered);
    filtered
}

fn should_include_workspace(workspace: &WorkspaceData, ctx: &FilterContext<'_>) -> bool {
    if matches_ignore_patterns(&workspace.name, ctx.ignore_patterns) {
        return false;
    }
    if let Some(bar_monitor) = ctx.bar_monitor
        && ctx.monitor_specific
        && workspace.output != bar_monitor
    {
        return false;
    }
    true
}

fn add_placeholder_workspaces(filtered: &mut Vec<FilteredWorkspace>, ctx: &FilterContext<'_>) {
    let existing_nums: HashSet<i32> = filtered.iter().map(|workspace| workspace.num).collect();
    let max_num = i32::from(ctx.min_workspace_count);

    for num in 1..=max_num {
        if existing_nums.contains(&num) {
            continue;
        }
        let name = num.to_string();
        if matches_ignore_patterns(&name, ctx.ignore_patterns) {
            continue;
        }
        filtered.push(FilteredWorkspace {
            id: i64::from(-num),
            num,
            name,
            windows: 0,
            urgent: false,
            is_placeholder: true,
        });
    }
}

fn sort_workspaces(filtered: &mut [FilteredWorkspace]) {
    filtered.sort_by(|a, b| match (a.num, b.num) {
        (-1, -1) => a.name.cmp(&b.name),
        (-1, _) => std::cmp::Ordering::Greater,
        (_, -1) => std::cmp::Ordering::Less,
        (an, bn) => an.cmp(&bn).then_with(|| a.name.cmp(&b.name)),
    });
}

pub(crate) fn calculate_navigation_index(current_idx: usize, direction: i64, total: usize) -> usize {
    if total == 0 {
        return 0;
    }
    if direction > 0 {
        (current_idx + 1) % total
    } else if current_idx == 0 {
        total - 1
    } else {
        current_idx - 1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_workspace(id: i64, num: i32, name: &str, output: &str, windows: u16) -> WorkspaceData {
        WorkspaceData {
            id,
            num,
            name: name.into(),
            output: output.into(),
            windows,
            urgent: false,
        }
    }

    #[test]
    fn drops_workspaces_from_other_monitors_when_monitor_specific() {
        let workspaces = vec![
            make_workspace(1, 1, "1", "DP-1", 1),
            make_workspace(2, 2, "2", "DP-2", 1),
            make_workspace(3, 3, "3", "DP-1", 0),
        ];
        let ctx = FilterContext {
            monitor_specific: true,
            min_workspace_count: 0,
            bar_monitor: Some("DP-1"),
            ignore_patterns: &[],
        };
        let result = filter_workspaces(&workspaces, &ctx);
        let nums: Vec<_> = result.iter().map(|workspace| workspace.num).collect();
        assert_eq!(nums, vec![1, 3]);
    }

    #[test]
    fn respects_ignore_patterns() {
        let workspaces = vec![
            make_workspace(1, 1, "1", "DP-1", 1),
            make_workspace(2, -1, "scratch", "DP-1", 1),
        ];
        let patterns = vec!["scratch".into()];
        let ctx = FilterContext {
            monitor_specific: false,
            min_workspace_count: 0,
            bar_monitor: None,
            ignore_patterns: &patterns,
        };
        let result = filter_workspaces(&workspaces, &ctx);
        let names: Vec<_> = result.iter().map(|workspace| workspace.name.clone()).collect();
        assert_eq!(names, vec!["1"]);
    }

    #[test]
    fn adds_placeholders_up_to_min_count() {
        let workspaces = vec![make_workspace(1, 1, "1", "DP-1", 1)];
        let ctx = FilterContext {
            monitor_specific: false,
            min_workspace_count: 3,
            bar_monitor: None,
            ignore_patterns: &[],
        };
        let result = filter_workspaces(&workspaces, &ctx);
        let nums: Vec<_> = result.iter().map(|workspace| workspace.num).collect();
        assert_eq!(nums, vec![1, 2, 3]);
    }

    #[test]
    fn sorts_numeric_before_named() {
        let workspaces = vec![
            make_workspace(3, -1, "music", "DP-1", 1),
            make_workspace(1, 2, "2", "DP-1", 0),
            make_workspace(2, 1, "1", "DP-1", 1),
        ];
        let ctx = FilterContext {
            monitor_specific: false,
            min_workspace_count: 0,
            bar_monitor: None,
            ignore_patterns: &[],
        };
        let result = filter_workspaces(&workspaces, &ctx);
        let names: Vec<_> = result.iter().map(|workspace| workspace.name.clone()).collect();
        assert_eq!(names, vec!["1", "2", "music"]);
    }
}
