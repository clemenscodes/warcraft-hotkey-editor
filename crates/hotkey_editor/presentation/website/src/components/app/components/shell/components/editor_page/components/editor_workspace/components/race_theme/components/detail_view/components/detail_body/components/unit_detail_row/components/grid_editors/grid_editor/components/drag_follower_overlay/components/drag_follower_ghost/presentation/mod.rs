use hotkey_editor_application::hotkey::HotkeyToken;
use crate::components::app::components::shell::components::editor_page::components::editor_workspace::components::race_theme::components::detail_view::components::detail_body::components::unit_detail_row::components::grid_editors::grid_editor::components::hotkey_badge::HotkeyBadgeState;
use crate::services::drag_state::DragFollower;
use super::state::GhostState;

#[derive(Clone, PartialEq)]
pub struct FollowerPresentation {
    pub(super) state: GhostState,
    pub(super) style: String,
    pub(super) badge_state: HotkeyBadgeState,
    pub(super) source: String,
    pub(super) alternative: String,
    pub(super) letter: HotkeyToken,
}

impl From<&DragFollower> for FollowerPresentation {
    fn from(follower: &DragFollower) -> Self {
        let visual = follower.visual();
        let left_side = follower.left_side();
        let top = follower.top();
        let width = follower.tile_width();
        let height = follower.tile_height();
        let style = format!(
            "left: {left_side}px; top: {top}px; width: {width}px; height: {height}px;",
        );
        let state = if visual.command_cell_state() {
            GhostState::Command
        } else {
            GhostState::Standard
        };
        let badge_state = if visual.passive_command_state() {
            HotkeyBadgeState::Passivity
        } else {
            HotkeyBadgeState::Standard
        };
        let source = visual.icon_source().to_string();
        let alternative = visual.label_text().to_string();
        let letter = visual.displayed_letter();
        Self {
            state,
            style,
            badge_state,
            source,
            alternative,
            letter,
        }
    }
}
