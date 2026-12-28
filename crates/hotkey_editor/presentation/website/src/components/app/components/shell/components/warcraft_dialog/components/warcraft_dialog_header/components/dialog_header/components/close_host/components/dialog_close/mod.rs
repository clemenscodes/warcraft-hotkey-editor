mod model;
mod view;

pub use view::DialogCloseView;
mod style;

use crate::components::app::components::shell::components::icons::ICON_CLOSE;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::DialogCloseModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn DialogClose(props: DialogCloseView) -> Element {
    let model = DialogCloseModel::from(&props);
    let click_handler = model.click_handler;
    rsx! {
        button {
            class: CLASS,
            r#type: "button",
            aria_label: "Close",
            onclick: click_handler,
            dangerous_inner_html: ICON_CLOSE,
        }
    }
}

assert_component!(DialogClose);
