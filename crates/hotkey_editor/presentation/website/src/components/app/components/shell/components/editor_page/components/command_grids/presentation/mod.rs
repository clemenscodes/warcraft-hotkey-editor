use hotkey_editor_application::grid::GridBehavior;
use super::data;
use super::model::CommandGridsModel;
use crate::components::app::components::shell::components::editor_page::components::editor_workspace::components::race_theme::components::detail_view::components::detail_body::components::unit_detail_row::components::grid_editors::grid_editor::GridEditorView;
use crate::services::custom_keys::context::use_loaded_keys;
use crate::services::drag_state::DragState;
use crate::services::drag_state::context::use_drag_state;
use crate::services::editor::state::EditorState;
use crate::services::editor::state::context::use_editor_state;
use crate::services::grid_layout::context::use_grid_layout;
use dioxus::prelude::Signal;
use std::sync::Arc;
use hotkey_editor_application::custom_keys::KeysText;
use hotkey_editor_application::grid::layout::GridLayout;
use hotkey_editor_application::slot::SlotIdentity;

pub(super) struct CommandGridsPresentation {
    pub(super) command_card: GridEditorView,
    pub(super) build_menu: Option<GridEditorView>,
    pub(super) uproot_state: Option<GridEditorView>,
    pub(super) research: Option<GridEditorView>,
}

impl CommandGridsPresentation {
    pub(super) fn compose(
        props: &CommandGridsModel,
        loaded_keys: Signal<KeysText>,
        grid_layout: Signal<GridLayout>,
        editor: EditorState,
        drag_state: DragState,
    ) -> Self {
        let command_slots = props.command_card_slots.clone();
        let command_card = Self::compose_configuration(
            props,
            loaded_keys,
            grid_layout,
            editor,
            drag_state,
            data::COMMAND_CARD,
            command_slots,
        );
        let build_menu = props.build_menu_slots.clone().map(|identities| {
            Self::compose_configuration(
                props,
                loaded_keys,
                grid_layout,
                editor,
                drag_state,
                data::BUILD_MENU,
                identities,
            )
        });
        let uproot_state = props.uprooted_menu_slots.clone().map(|identities| {
            Self::compose_configuration(
                props,
                loaded_keys,
                grid_layout,
                editor,
                drag_state,
                data::UPROOT_LABEL,
                identities,
            )
        });
        let research = props.research_menu_slots.clone().map(|identities| {
            Self::compose_configuration(
                props,
                loaded_keys,
                grid_layout,
                editor,
                drag_state,
                data::RESEARCH_MENU,
                identities,
            )
        });
        Self {
            command_card,
            build_menu,
            uproot_state,
            research,
        }
    }

    fn compose_configuration(
        props: &CommandGridsModel,
        loaded_keys: Signal<KeysText>,
        grid_layout: Signal<GridLayout>,
        editor: EditorState,
        drag_state: DragState,
        heading: &'static str,
        slot_identities: Arc<[SlotIdentity]>,
    ) -> GridEditorView {
        let host_unit_identity = props.unit_identity;
        GridEditorView {
            behavior: GridBehavior::default(),
            heading,
            slot_identities,
            loaded_keys,
            selected_slot: editor.selected_slot(),
            selected_unit: editor.selected_unit(),
            research_selection: editor.research_selection(),
            uproot_selection: editor.uproot_selection(),
            tier_overrides: editor.tier_overrides(),
            dragging_slot: drag_state.dragging_slot(),
            drop_target_tile: drag_state.drop_target_tile(),
            drag_follower: drag_state.drag_follower(),
            grid_layout,
            hotkey_update_state: editor.hotkey_update_state(),
            hotkey_assign_request: editor.hotkey_assign_request(),
            swap_restriction: false,
            draggable_restriction: Vec::new(),
            host_unit_identity,
        }
    }
}

pub(super) fn use_command_grids(props: &CommandGridsModel) -> CommandGridsPresentation {
    let loaded_keys = use_loaded_keys();
    let grid_layout = use_grid_layout();
    let editor = use_editor_state();
    let drag_state = use_drag_state();
    CommandGridsPresentation::compose(props, loaded_keys, grid_layout, editor, drag_state)
}
