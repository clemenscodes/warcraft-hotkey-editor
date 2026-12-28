mod model;
mod view;

pub use view::DropTargetRingView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::DropTargetRingModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn DropTargetRing(props: DropTargetRingView) -> Element {
    let model = DropTargetRingModel::from(&props);
    if !model.activity {
        return rsx! {};
    }
    rsx! {
        div {
            class: CLASS,
        }
    }
}

assert_component!(DropTargetRing);
