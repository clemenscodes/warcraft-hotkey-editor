mod model;
mod view;

pub use view::HeroLevelBackdropView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::HeroLevelBackdropModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn HeroLevelBackdrop(props: HeroLevelBackdropModel) -> Element {
    let onclick = props.onclick;
    rsx! {
        div {
            class: CLASS,
            onclick,
        }
    }
}

assert_component!(HeroLevelBackdrop);
