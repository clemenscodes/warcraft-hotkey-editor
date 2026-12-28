pub mod components;
mod model;
mod view;

pub use view::GridLayoutEditorButtonView;
mod style;

use components::grid_layout_editor_button_icon::GridLayoutEditorButtonIcon;
use components::layout_button_label::LayoutButtonLabel;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::GridLayoutEditorButtonModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn GridLayoutEditorButton(props: GridLayoutEditorButtonView) -> Element {
    let model = GridLayoutEditorButtonModel::from(&props);
    let open_state = model.open_state;
    let click_handler = model.click_handler;
    rsx! {
        button {
            class: CLASS,
            r#type: "button",
            aria_label: "Edit global hotkey layout",
            aria_haspopup: "dialog",
            aria_expanded: open_state,
            onclick: click_handler,
            GridLayoutEditorButtonIcon {}
            LayoutButtonLabel {}
        }
    }
}

assert_component!(GridLayoutEditorButton);
