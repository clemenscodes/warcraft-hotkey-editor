pub mod components;
mod model;
mod view;

pub use view::GridLayoutEditorDialogBodyView;
mod style;

use components::grid_layout_editor_dialog_content::GridLayoutEditorDialogContent;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::GridLayoutEditorDialogBodyModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn GridLayoutEditorDialogBody(props: GridLayoutEditorDialogBodyView) -> Element {
    let model = GridLayoutEditorDialogBodyModel::from(&props);
    let cells = model.cells;
    let toggle_state = model.toggle_state;
    let toggle_handler = model.toggle_handler;
    rsx! {
        div {
            class: CLASS,
            GridLayoutEditorDialogContent {
                cells,
                toggle_state,
                toggle_handler,
            }
        }
    }
}

assert_component!(GridLayoutEditorDialogBody);
