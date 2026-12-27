use keybind_application::grid::tile::TileMark;
use super::model::GridEditorTileModel;
use crate::components::app::components::shell::components::editor_page::components::editor_workspace::components::race_theme::components::detail_view::components::detail_body::components::unit_detail_row::components::grid_editors::grid_editor::components::hotkey_badge::HotkeyBadgeState;
use crate::components::app::components::shell::components::board_tile::GridTileState;
use crate::components::app::components::shell::components::tile_face::TileFaceView;
use dioxus::prelude::{EventHandler, KeyboardEvent, MouseEvent, PointerEvent};
use warcraft_core_grid::Coordinate;
use keybind_core_hotkey::HotkeyToken;
use keybind_application::grid::tile::Tile;
use domain_driven_design_core::presentation::Presentation;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::layer::Layer;

#[derive(Clone, PartialEq)]
pub(crate) struct EditorTile {
    pub(crate) coordinate: Coordinate,
    pub(crate) icon: Option<String>,
    pub(crate) label: String,
    pub(crate) hotkey: HotkeyToken,
    pub(crate) badge_state: HotkeyBadgeState,
    pub(crate) state: GridTileState,
    pub(crate) is_dragging_source: bool,
    pub(crate) drag_hover: bool,
    pub(crate) is_focusable: bool,
    pub(crate) draggable: bool,
    pub(crate) onkeydown: EventHandler<KeyboardEvent>,
    pub(crate) onpointerdown: EventHandler<PointerEvent>,
    pub(crate) onpointermove: EventHandler<PointerEvent>,
    pub(crate) onpointerup: EventHandler<PointerEvent>,
    pub(crate) onpointercancel: EventHandler<PointerEvent>,
    pub(crate) onlostpointercapture: EventHandler<PointerEvent>,
    pub(crate) onclick: EventHandler<MouseEvent>,
    pub(crate) ondoubleclick: EventHandler<MouseEvent>,
}

impl From<&Tile> for EditorTile {
    fn from(tile: &Tile) -> Self {
        let face = TileFaceView::from(tile);
        let TileFaceView {
            coordinate,
            icon,
            label,
            hotkey,
            badge_state,
            state,
            ..
        } = face;
        let is_focusable = tile.maybe_slot().is_some();
        let draggable = tile.has_mark(TileMark::DragHandle);
        Self {
            coordinate,
            icon,
            label,
            hotkey,
            badge_state,
            state,
            is_dragging_source: false,
            drag_hover: false,
            is_focusable,
            draggable,
            onkeydown: EventHandler::default(),
            onpointerdown: EventHandler::default(),
            onpointermove: EventHandler::default(),
            onpointerup: EventHandler::default(),
            onpointercancel: EventHandler::default(),
            onlostpointercapture: EventHandler::default(),
            onclick: EventHandler::default(),
            ondoubleclick: EventHandler::default(),
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct EditorTileChrome {
    pub(super) tabindex: &'static str,
    pub(super) onkeydown: EventHandler<KeyboardEvent>,
    pub(super) onpointerdown: EventHandler<PointerEvent>,
    pub(super) onpointermove: EventHandler<PointerEvent>,
    pub(super) onpointerup: EventHandler<PointerEvent>,
    pub(super) onpointercancel: EventHandler<PointerEvent>,
    pub(super) onlostpointercapture: EventHandler<PointerEvent>,
    pub(super) onclick: EventHandler<MouseEvent>,
    pub(super) ondoubleclick: EventHandler<MouseEvent>,
}

impl From<&GridEditorTileModel> for EditorTileChrome {
    fn from(props: &GridEditorTileModel) -> Self {
        let tabindex = if props.is_focusable { "0" } else { "-1" };
        let onkeydown = props.onkeydown;
        let onpointerdown = props.onpointerdown;
        let onpointermove = props.onpointermove;
        let onpointerup = props.onpointerup;
        let onpointercancel = props.onpointercancel;
        let onlostpointercapture = props.onlostpointercapture;
        let onclick = props.onclick;
        let ondoubleclick = props.ondoubleclick;
        Self {
            tabindex,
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

impl Layer for EditorTileChrome {
    type Layer = PresentationLayer;
}

impl Presentation for EditorTileChrome {
    type Model = GridEditorTileModel;
}
