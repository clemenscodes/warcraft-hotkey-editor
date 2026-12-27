pub mod components;
mod model;
mod view;

pub use view::CloseHostView;
mod style;

use components::dialog_close::DialogClose;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::CloseHostModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn CloseHost(props: CloseHostModel) -> Element {
    let onclick = props.onclick;
    rsx! {
        div {
            class: CLASS,
            DialogClose {
                onclick,
            }
        }
    }
}

assert_component!(CloseHost);
