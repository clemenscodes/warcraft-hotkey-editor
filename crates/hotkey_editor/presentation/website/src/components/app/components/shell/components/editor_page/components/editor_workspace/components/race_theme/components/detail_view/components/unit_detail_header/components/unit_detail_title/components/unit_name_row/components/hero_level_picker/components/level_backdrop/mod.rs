mod model;
mod view;

pub use view::LevelBackdropView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::LevelBackdropModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn LevelBackdrop(props: LevelBackdropView) -> Element {
    let model = LevelBackdropModel::from(&props);
    let click_handler = model.click_handler;
    rsx! {
        div {
            class: CLASS,
            onclick: click_handler,
        }
    }
}

assert_component!(LevelBackdrop);
