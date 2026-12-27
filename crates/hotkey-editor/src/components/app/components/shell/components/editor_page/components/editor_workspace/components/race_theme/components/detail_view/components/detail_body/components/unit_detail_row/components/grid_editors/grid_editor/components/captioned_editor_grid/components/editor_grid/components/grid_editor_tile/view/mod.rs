use crate::components::app::components::shell::components::editor_page::components::editor_workspace::components::race_theme::components::detail_view::components::detail_body::components::unit_detail_row::components::grid_editors::grid_editor::components::hotkey_badge::HotkeyBadgeState;
use crate::components::app::components::shell::components::board_tile::GridTileState;
use dioxus::prelude::{EventHandler, KeyboardEvent, MouseEvent, PointerEvent};
use warcraft_core_grid::Coordinate;
use keybind_core_hotkey::HotkeyToken;
use domain_driven_design_core::view::View;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::layer::Layer;

#[derive(Clone, PartialEq)]
pub struct GridEditorTileView {
    pub coordinate: Coordinate,
    pub icon: Option<String>,
    pub label: String,
    pub hotkey: HotkeyToken,
    pub badge_state: HotkeyBadgeState,
    pub state: GridTileState,
    pub is_dragging_source: bool,
    pub drag_hover: bool,
    pub is_focusable: bool,
    pub draggable: bool,
    pub onkeydown: EventHandler<KeyboardEvent>,
    pub onpointerdown: EventHandler<PointerEvent>,
    pub onpointermove: EventHandler<PointerEvent>,
    pub onpointerup: EventHandler<PointerEvent>,
    pub onpointercancel: EventHandler<PointerEvent>,
    pub onlostpointercapture: EventHandler<PointerEvent>,
    pub onclick: EventHandler<MouseEvent>,
    pub ondoubleclick: EventHandler<MouseEvent>,
}

impl Layer for GridEditorTileView {
    type Layer = PresentationLayer;
}

impl View for GridEditorTileView {}
