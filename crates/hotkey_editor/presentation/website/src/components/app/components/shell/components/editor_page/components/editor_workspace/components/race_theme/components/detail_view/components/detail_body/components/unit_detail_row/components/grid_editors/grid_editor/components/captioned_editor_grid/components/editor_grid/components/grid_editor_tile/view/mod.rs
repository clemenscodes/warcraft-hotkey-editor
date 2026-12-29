use crate::components::app::components::shell::components::editor_page::components::editor_workspace::components::race_theme::components::detail_view::components::detail_body::components::unit_detail_row::components::grid_editors::grid_editor::components::hotkey_badge::HotkeyBadgeState;
use crate::components::app::components::shell::components::board_tile::GridTileState;
use dioxus::prelude::{EventHandler, KeyboardEvent, MouseEvent, PointerEvent, Props};
use hotkey_editor_application::coordinate::Coordinate;
use hotkey_editor_application::hotkey::HotkeyToken;
use domain_driven_design_application::view::View;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::layer::Layer;

#[derive(Props, Clone, PartialEq)]
pub struct GridEditorTileView {
    pub coordinate: Coordinate,
    #[props(default)]
    pub icon: Option<String>,
    #[props(default)]
    pub label: String,
    pub hotkey: HotkeyToken,
    #[props(default)]
    pub badge_state: HotkeyBadgeState,
    #[props(default)]
    pub state: GridTileState,
    #[props(default)]
    pub drag_source_state: bool,
    #[props(default)]
    pub drag_hover: bool,
    #[props(default)]
    pub focus_permission: bool,
    #[props(default)]
    pub drag_permission: bool,
    #[props(default)]
    pub key_press_handler: EventHandler<KeyboardEvent>,
    #[props(default)]
    pub pointer_down_handler: EventHandler<PointerEvent>,
    #[props(default)]
    pub pointer_move_handler: EventHandler<PointerEvent>,
    #[props(default)]
    pub pointer_up_handler: EventHandler<PointerEvent>,
    #[props(default)]
    pub pointer_cancellation_handler: EventHandler<PointerEvent>,
    #[props(default)]
    pub capture_loss_handler: EventHandler<PointerEvent>,
    #[props(default)]
    pub click_handler: EventHandler<MouseEvent>,
    #[props(default)]
    pub double_click_handler: EventHandler<MouseEvent>,
}

impl Layer for GridEditorTileView {
    type Layer = PresentationLayer;
}

impl View for GridEditorTileView {}
