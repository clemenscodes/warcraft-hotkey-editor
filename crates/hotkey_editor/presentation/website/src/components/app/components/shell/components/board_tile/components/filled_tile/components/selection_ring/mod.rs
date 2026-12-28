mod model;
mod view;

pub use view::SelectionRingView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::SelectionRingModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn SelectionRing(props: SelectionRingView) -> Element {
    let model = SelectionRingModel::from(&props);
    if !model.selection {
        return rsx! {};
    }
    rsx! {
        div {
            class: CLASS,
        }
    }
}

assert_component!(SelectionRing);
