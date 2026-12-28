mod model;
mod presentation;
mod style;
mod view;

pub use view::ToastCloseView;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::ToastCloseModel;
use presentation::ToastClosePresentation;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn ToastClose(props: ToastCloseView) -> Element {
    let model = ToastCloseModel::from(&props);
    let ToastClosePresentation { click_handler } = ToastClosePresentation::from(&model);
    rsx! {
        button {
            class: CLASS,
            r#type: "button",
            "aria-label": "close",
            onclick: click_handler,
            "\u{00d7}"
        }
    }
}

assert_component!(ToastClose);
