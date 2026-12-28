mod model;
mod view;

pub use view::HighlightOverlayView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::HighlightOverlayModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn HighlightOverlay(props: HighlightOverlayView) -> Element {
    let model = HighlightOverlayModel::from(&props);
    if !model.activity {
        return rsx! {};
    }
    rsx! {
        div {
            class: CLASS,
        }
    }
}

assert_component!(HighlightOverlay);
