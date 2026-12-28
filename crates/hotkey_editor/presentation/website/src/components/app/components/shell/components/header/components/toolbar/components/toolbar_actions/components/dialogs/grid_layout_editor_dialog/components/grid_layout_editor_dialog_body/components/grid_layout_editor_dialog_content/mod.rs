pub mod components;
mod model;
mod view;

pub use view::GridLayoutEditorDialogContentView;
mod style;

use components::introduction_text::IntroductionText;
use components::layout_workspace::LayoutWorkspace;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::GridLayoutEditorDialogContentModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn GridLayoutEditorDialogContent(props: GridLayoutEditorDialogContentView) -> Element {
    let model = GridLayoutEditorDialogContentModel::from(&props);
    let cells = model.cells;
    let toggle_state = model.toggle_state;
    let toggle_handler = model.toggle_handler;
    rsx! {
        div {
            class: CLASS,
            IntroductionText {}
            LayoutWorkspace {
                cells,
                check_state: toggle_state,
                toggle_handler,
            }
        }
    }
}

assert_component!(GridLayoutEditorDialogContent);
