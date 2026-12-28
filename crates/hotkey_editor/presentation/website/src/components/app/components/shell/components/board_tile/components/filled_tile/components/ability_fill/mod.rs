mod model;
mod view;

pub use view::AbilityFillView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::AbilityFillModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn AbilityFill(props: AbilityFillView) -> Element {
    let model = AbilityFillModel::from(&props);
    if !model.activity {
        return rsx! {};
    }
    rsx! {
        div {
            class: CLASS,
        }
    }
}

assert_component!(AbilityFill);
