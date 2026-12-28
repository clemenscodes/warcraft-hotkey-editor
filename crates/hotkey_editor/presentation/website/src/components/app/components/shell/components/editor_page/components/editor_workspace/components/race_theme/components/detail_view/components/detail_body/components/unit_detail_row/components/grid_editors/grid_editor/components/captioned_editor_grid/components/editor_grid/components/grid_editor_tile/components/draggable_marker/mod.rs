mod model;
mod view;

mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::DraggableMarkerModel;
use style::CLASS;
use tw_macro::assert_component;
use view::DraggableMarkerView;

#[component]
pub fn DraggableMarker(props: DraggableMarkerView) -> Element {
    let model = DraggableMarkerModel::from(&props);
    if !model.activity {
        return rsx! {};
    }
    rsx! {
        div {
            class: CLASS,
        }
    }
}

assert_component!(DraggableMarker);
