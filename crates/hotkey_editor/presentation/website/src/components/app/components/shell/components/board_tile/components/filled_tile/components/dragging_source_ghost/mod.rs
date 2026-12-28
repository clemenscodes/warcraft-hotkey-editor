mod model;
mod view;

pub use view::DraggingSourceGhostView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::DraggingSourceGhostModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn DraggingSourceGhost(props: DraggingSourceGhostView) -> Element {
    let model = DraggingSourceGhostModel::from(&props);
    if !model.activity {
        return rsx! {};
    }
    rsx! {
        div {
            class: CLASS,
        }
    }
}

assert_component!(DraggingSourceGhost);
