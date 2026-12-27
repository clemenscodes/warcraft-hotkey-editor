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
pub fn GridLayoutEditorDialogContent(props: GridLayoutEditorDialogContentModel) -> Element {
    let cells = props.cells;
    let toggle_state = props.toggle_state;
    let on_toggle = props.on_toggle;
    rsx! {
        div {
            class: CLASS,
            IntroductionText {}
            LayoutWorkspace {
                cells,
                check_state: toggle_state,
                on_toggle,
            }
        }
    }
}

assert_component!(GridLayoutEditorDialogContent);
