mod model;
mod view;

pub use view::DropTargetOverlayView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::DropTargetOverlayModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn DropTargetOverlay(props: DropTargetOverlayView) -> Element {
    let model = DropTargetOverlayModel::from(&props);
    if !model.activity {
        return rsx! {};
    }
    rsx! {
        div {
            class: CLASS,
        }
    }
}

assert_component!(DropTargetOverlay);
