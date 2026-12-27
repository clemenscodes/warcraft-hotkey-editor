mod model;
mod view;

pub use view::MenuBackdropView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::MenuBackdropModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn MenuBackdrop(props: MenuBackdropModel) -> Element {
    let onclick = props.onclick;
    rsx! {
        div {
            class: CLASS,
            role: "button",
            aria_label: "Close menu",
            tabindex: "-1",
            onclick,
        }
    }
}

assert_component!(MenuBackdrop);
