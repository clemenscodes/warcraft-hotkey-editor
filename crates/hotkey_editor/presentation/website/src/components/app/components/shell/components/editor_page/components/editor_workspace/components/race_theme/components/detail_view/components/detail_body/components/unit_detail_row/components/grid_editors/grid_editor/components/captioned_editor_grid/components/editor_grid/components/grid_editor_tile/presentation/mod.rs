use hotkey_editor_application::grid::tile::TileMark;
use super::model::GridEditorTileModel;
use crate::components::app::components::shell::components::editor_page::components::editor_workspace::components::race_theme::components::detail_view::components::detail_body::components::unit_detail_row::components::grid_editors::grid_editor::components::hotkey_badge::HotkeyBadgeState;
use crate::components::app::components::shell::components::board_tile::GridTileState;
use crate::components::app::components::shell::components::tile_face::TileFaceView;
use dioxus::prelude::{EventHandler, KeyboardEvent, MouseEvent, PointerEvent};
use hotkey_editor_application::coordinate::Coordinate;
use hotkey_editor_application::hotkey::HotkeyToken;
use hotkey_editor_application::grid::tile::Tile;
use domain_driven_design_application::presentation::Presentation;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::layer::Layer;

#[derive(Clone, PartialEq)]
pub(crate) struct EditorTile {
    pub(crate) coordinate: Coordinate,
    pub(crate) icon: Option<String>,
    pub(crate) label: String,
    pub(crate) hotkey: HotkeyToken,
    pub(crate) badge_state: HotkeyBadgeState,
    pub(crate) state: GridTileState,
    pub(crate) drag_source_state: bool,
    pub(crate) drag_hover: bool,
    pub(crate) focus_permission: bool,
    pub(crate) drag_permission: bool,
    pub(crate) key_press_handler: EventHandler<KeyboardEvent>,
    pub(crate) pointer_down_handler: EventHandler<PointerEvent>,
    pub(crate) pointer_move_handler: EventHandler<PointerEvent>,
    pub(crate) pointer_up_handler: EventHandler<PointerEvent>,
    pub(crate) pointer_cancellation_handler: EventHandler<PointerEvent>,
    pub(crate) capture_loss_handler: EventHandler<PointerEvent>,
    pub(crate) click_handler: EventHandler<MouseEvent>,
    pub(crate) double_click_handler: EventHandler<MouseEvent>,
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
        let focus_permission = tile.slot_identity.is_some();
        let drag_permission = tile.has_mark(TileMark::DragHandle);
        Self {
            coordinate,
            icon,
            label,
            hotkey,
            badge_state,
            state,
            drag_source_state: false,
            drag_hover: false,
            focus_permission,
            drag_permission,
            key_press_handler: EventHandler::default(),
            pointer_down_handler: EventHandler::default(),
            pointer_move_handler: EventHandler::default(),
            pointer_up_handler: EventHandler::default(),
            pointer_cancellation_handler: EventHandler::default(),
            capture_loss_handler: EventHandler::default(),
            click_handler: EventHandler::default(),
            double_click_handler: EventHandler::default(),
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct EditorTileChrome {
    pub(super) tab_index: &'static str,
    pub(super) key_press_handler: EventHandler<KeyboardEvent>,
    pub(super) pointer_down_handler: EventHandler<PointerEvent>,
    pub(super) pointer_move_handler: EventHandler<PointerEvent>,
    pub(super) pointer_up_handler: EventHandler<PointerEvent>,
    pub(super) pointer_cancellation_handler: EventHandler<PointerEvent>,
    pub(super) capture_loss_handler: EventHandler<PointerEvent>,
    pub(super) click_handler: EventHandler<MouseEvent>,
    pub(super) double_click_handler: EventHandler<MouseEvent>,
}

impl From<&GridEditorTileModel> for EditorTileChrome {
    fn from(props: &GridEditorTileModel) -> Self {
        let tab_index = if props.focus_permission { "0" } else { "-1" };
        let key_press_handler = props.key_press_handler;
        let pointer_down_handler = props.pointer_down_handler;
        let pointer_move_handler = props.pointer_move_handler;
        let pointer_up_handler = props.pointer_up_handler;
        let pointer_cancellation_handler = props.pointer_cancellation_handler;
        let capture_loss_handler = props.capture_loss_handler;
        let click_handler = props.click_handler;
        let double_click_handler = props.double_click_handler;
        Self {
            tab_index,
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

impl Layer for EditorTileChrome {
    type Layer = PresentationLayer;
}

impl Presentation for EditorTileChrome {
    type Model = GridEditorTileModel;
}
