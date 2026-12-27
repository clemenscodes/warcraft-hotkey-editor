use super::data;
use super::model::CommandGridsModel;
use crate::components::app::components::shell::components::editor_page::components::editor_workspace::components::race_theme::components::detail_view::components::detail_body::components::unit_detail_row::components::grid_editors::grid_editor::GridEditorView;
use crate::services::customkeys::context::use_loaded_keys;
use crate::services::drag_state::DragState;
use crate::services::drag_state::context::use_drag_state;
use crate::services::editor_state::EditorState;
use crate::services::editor_state::context::use_editor_state;
use crate::services::grid_layout::context::use_grid_layout;
use dioxus::prelude::Signal;
use std::rc::Rc;
use keybind_core_custom_keys::CustomKeys;
use keybind_core_layout::GridLayout;
use keybind_core_slot::SlotIdentity;

pub(super) struct CommandGridsPresentation {
    pub(super) command_card: GridEditorView,
    pub(super) build_menu: Option<GridEditorView>,
    pub(super) uproot_state: Option<GridEditorView>,
    pub(super) research: Option<GridEditorView>,
}

impl CommandGridsPresentation {
    pub(super) fn build(
        props: &CommandGridsModel,
        loaded_keys: Signal<Option<CustomKeys>>,
        grid_layout: Signal<GridLayout>,
        editor: EditorState,
        drag_state: DragState,
    ) -> Self {
        let command_slots = props.command_card_slots.clone();
        let command_card = Self::config(
            props,
            loaded_keys,
            grid_layout,
            editor,
            drag_state,
            data::COMMAND_CARD,
            command_slots,
        );
        let build_menu = props.build_menu_slots.clone().map(|ids| {
            Self::config(
                props,
                loaded_keys,
                grid_layout,
                editor,
                drag_state,
                data::BUILD_MENU,
                ids,
            )
        });
        let uproot_state = props.uprooted_menu_slots.clone().map(|ids| {
            Self::config(
                props,
                loaded_keys,
                grid_layout,
                editor,
                drag_state,
                data::UPROOT_LABEL,
                ids,
            )
        });
        let research = props.research_menu_slots.clone().map(|ids| {
            Self::config(
                props,
                loaded_keys,
                grid_layout,
                editor,
                drag_state,
                data::RESEARCH_MENU,
                ids,
            )
        });
        Self {
            command_card,
            build_menu,
            uproot_state,
            research,
        }
    }

    fn config(
        props: &CommandGridsModel,
        loaded_keys: Signal<Option<CustomKeys>>,
        grid_layout: Signal<GridLayout>,
        editor: EditorState,
        drag_state: DragState,
        heading: &'static str,
        slot_ids: Rc<[SlotIdentity]>,
    ) -> GridEditorView {
        let host_unit_id = props.unit_id;
        GridEditorView {
            heading,
            slot_ids,
            loaded_keys,
            selected_slot: editor.selected_slot(),
            selected_unit: editor.selected_unit(),
            selected_from_research: editor.selected_from_research(),
            uproot_selection: editor.uproot_selection(),
            tier_overrides: editor.tier_overrides(),
            dragging_slot: drag_state.dragging_slot(),
            drop_target_tile: drag_state.drop_target_tile(),
            drag_follower: drag_state.drag_follower(),
            grid_layout,
            update_hotkeys_on_move: editor.update_hotkeys_on_move(),
            hotkey_assign_request: editor.hotkey_assign_request(),
            prevent_swap_on_drop: false,
            restrict_draggable_to: Vec::new(),
            host_unit_id,
        }
    }
}

pub(super) fn use_command_grids(props: &CommandGridsModel) -> CommandGridsPresentation {
    let loaded_keys = use_loaded_keys();
    let grid_layout = use_grid_layout();
    let editor = use_editor_state();
    let drag_state = use_drag_state();
    CommandGridsPresentation::build(props, loaded_keys, grid_layout, editor, drag_state)
}
