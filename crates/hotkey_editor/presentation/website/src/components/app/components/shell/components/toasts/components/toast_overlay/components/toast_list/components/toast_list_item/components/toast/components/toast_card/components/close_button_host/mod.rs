pub mod components;
mod model;
mod view;

pub use view::CloseButtonHostView;
mod style;

use components::toast_close::ToastClose;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::CloseButtonHostModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn CloseButtonHost(props: CloseButtonHostView) -> Element {
    let model = CloseButtonHostModel::from(&props);
    let identity = model.identity;
    let remove_handler = model.remove_handler;
    rsx! {
        div {
            class: CLASS,
            ToastClose {
                identity,
                remove_handler,
            }
        }
    }
}

assert_component!(CloseButtonHost);
