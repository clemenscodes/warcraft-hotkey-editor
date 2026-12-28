pub mod components;
mod data;
mod model;
mod presentation;
mod view;

pub use view::GridLayoutEditorDialogView;

use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::key_picker_dialog::KeyPickerDialog;
use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::dialog_footer::DialogFooterView;
use crate::components::app::components::shell::components::warcraft_dialog::WarcraftDialog;
use components::grid_layout_editor_dialog_body::GridLayoutEditorDialogBodyView;
use dioxus::prelude::{Element, component, rsx};
use model::GridLayoutEditorDialogModel;
use presentation::GridLayoutEditorDialogPresentation;
use presentation::use_grid_layout_editor_dialog;
use tw_macro::assert_component;

#[component]
pub fn GridLayoutEditorDialog(props: GridLayoutEditorDialogView) -> Element {
    let model = GridLayoutEditorDialogModel::from(&props);
    let GridLayoutEditorDialogPresentation {
        open_state,
        open_change_handler,
        title,
        cells,
        toggle_state,
        toggle_handler,
        adoption_handler,
        picker_state,
        picker_title,
        picker_rows,
        picker_conflict_permission,
        pick_handler,
        picker_close_handler,
    } = use_grid_layout_editor_dialog(&model);
    let body = GridLayoutEditorDialogBodyView {
        cells,
        toggle_state,
        toggle_handler,
    };
    let footer = DialogFooterView {
        label: data::ADOPTION_LABEL,
        click_handler: adoption_handler,
    };
    rsx! {
        WarcraftDialog::<GridLayoutEditorDialogBodyView,DialogFooterView> {
            title,
            body,
            footer,
            open_state: open_state,
            open_change_handler,
        }
        if open_state {
            KeyPickerDialog {
                title: picker_title,
                rows: picker_rows,
                open_state: picker_state,
                conflict_permission: picker_conflict_permission,
                pick_handler,
                close_handler: picker_close_handler,
            }
        }
    }
}

assert_component!(GridLayoutEditorDialog);
