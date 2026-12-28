mod model;
mod view;

pub use view::BlockedDropTargetOverlayView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::BlockedDropTargetOverlayModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn BlockedDropTargetOverlay(props: BlockedDropTargetOverlayView) -> Element {
    let model = BlockedDropTargetOverlayModel::from(&props);
    if !model.activity {
        return rsx! {};
    }
    rsx! {
        div {
            class: CLASS,
        }
    }
}

assert_component!(BlockedDropTargetOverlay);
