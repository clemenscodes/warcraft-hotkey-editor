use super::view::GridEditorTileView;
use crate::components::app::components::shell::components::editor_page::components::editor_workspace::components::race_theme::components::detail_view::components::detail_body::components::unit_detail_row::components::grid_editors::grid_editor::components::hotkey_badge::HotkeyBadgeState;
use crate::components::app::components::shell::components::board_tile::GridTileState;
use dioxus::prelude::{EventHandler, KeyboardEvent, MouseEvent, PointerEvent};
use hotkey_editor_application::coordinate::Coordinate;
use hotkey_editor_application::hotkey::HotkeyToken;
use domain_driven_design_application::model::Model;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::layer::Layer;

#[derive(Clone, PartialEq)]
pub struct GridEditorTileModel {
    pub coordinate: Coordinate,
    pub icon: Option<String>,
    pub label: String,
    pub hotkey: HotkeyToken,
    pub badge_state: HotkeyBadgeState,
    pub state: GridTileState,
    pub drag_source_state: bool,
    pub drag_hover: bool,
    pub focus_permission: bool,
    pub drag_permission: bool,
    pub key_press_handler: EventHandler<KeyboardEvent>,
    pub pointer_down_handler: EventHandler<PointerEvent>,
    pub pointer_move_handler: EventHandler<PointerEvent>,
    pub pointer_up_handler: EventHandler<PointerEvent>,
    pub pointer_cancellation_handler: EventHandler<PointerEvent>,
    pub capture_loss_handler: EventHandler<PointerEvent>,
    pub click_handler: EventHandler<MouseEvent>,
    pub double_click_handler: EventHandler<MouseEvent>,
}

impl From<&GridEditorTileView> for GridEditorTileModel {
    fn from(view: &GridEditorTileView) -> Self {
        let GridEditorTileView {
            coordinate,
            icon,
            label,
            hotkey,
            badge_state,
            state,
            drag_source_state,
            drag_hover,
            focus_permission,
            drag_permission,
            key_press_handler,
            pointer_down_handler,
            pointer_move_handler,
            pointer_up_handler,
            pointer_cancellation_handler,
            capture_loss_handler,
            click_handler,
            double_click_handler,
        } = view.clone();
        Self {
            coordinate,
            icon,
            label,
            hotkey,
            badge_state,
            state,
            drag_source_state,
            drag_hover,
            focus_permission,
            drag_permission,
            key_press_handler,
            pointer_down_handler,
            pointer_move_handler,
            pointer_up_handler,
            pointer_cancellation_handler,
            capture_loss_handler,
            click_handler,
            double_click_handler,
        }
    }
}

impl Layer for GridEditorTileModel {
    type Layer = PresentationLayer;
}

impl Model for GridEditorTileModel {
    type View = GridEditorTileView;
}
