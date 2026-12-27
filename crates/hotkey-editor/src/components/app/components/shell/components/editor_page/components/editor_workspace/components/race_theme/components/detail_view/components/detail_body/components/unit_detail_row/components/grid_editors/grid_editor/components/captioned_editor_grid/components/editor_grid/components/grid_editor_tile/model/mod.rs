use super::view::GridEditorTileView;
use crate::components::app::components::shell::components::editor_page::components::editor_workspace::components::race_theme::components::detail_view::components::detail_body::components::unit_detail_row::components::grid_editors::grid_editor::components::hotkey_badge::HotkeyBadgeState;
use crate::components::app::components::shell::components::board_tile::GridTileState;
use dioxus::prelude::{EventHandler, KeyboardEvent, MouseEvent, PointerEvent, Props};
use warcraft_core_grid::Column;
use warcraft_core_grid::Coordinate;
use keybind_core_hotkey::HotkeyToken;
use warcraft_core_grid::Row;
use domain_driven_design_core::model::Model;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::layer::Layer;

#[derive(Props, Clone, PartialEq)]
pub struct GridEditorTileModel {
    #[props(default = Coordinate::from((Column::LeftEdge, Row::Top)))]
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
    pub is_dragging_source: bool,
    #[props(default)]
    pub drag_hover: bool,
    #[props(default)]
    pub is_focusable: bool,
    #[props(default)]
    pub draggable: bool,
    #[props(default)]
    pub onkeydown: EventHandler<KeyboardEvent>,
    #[props(default)]
    pub onpointerdown: EventHandler<PointerEvent>,
    #[props(default)]
    pub onpointermove: EventHandler<PointerEvent>,
    #[props(default)]
    pub onpointerup: EventHandler<PointerEvent>,
    #[props(default)]
    pub onpointercancel: EventHandler<PointerEvent>,
    #[props(default)]
    pub onlostpointercapture: EventHandler<PointerEvent>,
    #[props(default)]
    pub onclick: EventHandler<MouseEvent>,
    #[props(default)]
    pub ondoubleclick: EventHandler<MouseEvent>,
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
            is_dragging_source,
            drag_hover,
            is_focusable,
            draggable,
            onkeydown,
            onpointerdown,
            onpointermove,
            onpointerup,
            onpointercancel,
            onlostpointercapture,
            onclick,
            ondoubleclick,
        } = view.clone();
        Self {
            coordinate,
            icon,
            label,
            hotkey,
            badge_state,
            state,
            is_dragging_source,
            drag_hover,
            is_focusable,
            draggable,
            onkeydown,
            onpointerdown,
            onpointermove,
            onpointerup,
            onpointercancel,
            onlostpointercapture,
            onclick,
            ondoubleclick,
        }
    }
}

impl Layer for GridEditorTileModel {
    type Layer = PresentationLayer;
}

impl Model for GridEditorTileModel {
    type View = GridEditorTileView;
}
