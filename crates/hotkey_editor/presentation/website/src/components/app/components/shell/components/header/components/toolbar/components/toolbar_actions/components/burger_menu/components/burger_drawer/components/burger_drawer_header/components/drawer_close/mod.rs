mod model;
mod view;

pub use view::DrawerCloseView;
mod style;

use crate::components::app::components::shell::components::icons::ICON_CLOSE;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::DrawerCloseModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn DrawerClose(props: DrawerCloseView) -> Element {
    let model = DrawerCloseModel::from(&props);
    let click_handler = model.click_handler;
    rsx! {
        button {
            class: CLASS,
            r#type: "button",
            aria_label: "Close menu",
            onclick: click_handler,
            dangerous_inner_html: ICON_CLOSE,
        }
    }
}

assert_component!(DrawerClose);
