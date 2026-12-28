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
pub fn CloseHost(props: CloseHostView) -> Element {
    let model = CloseHostModel::from(&props);
    let click_handler = model.click_handler;
    rsx! {
        div {
            class: CLASS,
            DialogClose {
                click_handler,
            }
        }
    }
}

assert_component!(CloseHost);
