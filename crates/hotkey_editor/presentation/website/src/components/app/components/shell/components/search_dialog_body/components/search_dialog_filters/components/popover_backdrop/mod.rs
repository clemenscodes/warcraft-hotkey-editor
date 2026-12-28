mod model;
mod view;

pub use view::PopoverBackdropView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::PopoverBackdropModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn PopoverBackdrop(props: PopoverBackdropView) -> Element {
    let model = PopoverBackdropModel::from(&props);
    let click_handler = model.click_handler;
    rsx! {
        div {
            class: CLASS,
            onclick: click_handler,
        }
    }
}

assert_component!(PopoverBackdrop);
