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
pub fn CloseButtonHost(props: CloseButtonHostModel) -> Element {
    let id = props.id;
    let on_remove = props.on_remove;
    rsx! {
        div {
            class: CLASS,
            ToastClose {
                id,
                on_remove,
            }
        }
    }
}

assert_component!(CloseButtonHost);
