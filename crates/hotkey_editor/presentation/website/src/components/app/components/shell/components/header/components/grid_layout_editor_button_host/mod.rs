pub mod components;
mod presentation;
mod style;

use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::grid_layout_editor_dialog::GridLayoutEditorDialog;
use components::grid_layout_editor_button::GridLayoutEditorButton;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use presentation::use_grid_layout_editor_button;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn GridLayoutEditorButtonHost() -> Element {
    let button = use_grid_layout_editor_button();
    let open_state = button.open_state;
    let pointer_down_handler = button.pointer_down_handler;
    let click_handler = button.click_handler;
    let open_change_handler = button.open_change_handler;
    rsx! {
        div {
            class: CLASS,
            onpointerdown: pointer_down_handler,
            GridLayoutEditorButton {
                open_state,
                click_handler,
            }
            GridLayoutEditorDialog {
                open_state: open_state,
                open_change_handler,
            }
        }
    }
}

assert_component!(GridLayoutEditorButtonHost);
