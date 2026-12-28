mod model;
mod view;

pub use view::DialogFooterButtonView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::DialogFooterButtonModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn DialogFooterButton(props: DialogFooterButtonView) -> Element {
    let model = DialogFooterButtonModel::from(&props);
    let click_handler = model.click_handler;
    let label = model.label;
    rsx! {
        button {
            class: CLASS,
            r#type: "button",
            onclick: click_handler,
            {label}
        }
    }
}

assert_component!(DialogFooterButton);
