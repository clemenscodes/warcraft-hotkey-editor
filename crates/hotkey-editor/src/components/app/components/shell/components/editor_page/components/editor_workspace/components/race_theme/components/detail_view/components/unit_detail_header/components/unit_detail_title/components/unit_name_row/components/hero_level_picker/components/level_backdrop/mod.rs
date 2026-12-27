mod model;
mod view;

pub use view::LevelBackdropView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::LevelBackdropModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn LevelBackdrop(props: LevelBackdropModel) -> Element {
    let onclick = props.onclick;
    rsx! {
        div {
            class: CLASS,
            onclick,
        }
    }
}

assert_component!(LevelBackdrop);
