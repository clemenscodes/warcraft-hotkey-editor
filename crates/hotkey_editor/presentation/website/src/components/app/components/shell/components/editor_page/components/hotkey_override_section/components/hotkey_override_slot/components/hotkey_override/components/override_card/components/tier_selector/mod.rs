pub mod components;
mod model;
mod style;
mod view;

pub use view::TierSelectorView;

use components::tier_stepper::TierStepper;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::TierSelectorModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn TierSelector(props: TierSelectorView) -> Element {
    let model = TierSelectorModel::from(&props);
    if !model.visibility {
        return rsx! {};
    }
    let label = model.label;
    let previous_handler = model.previous_handler;
    let next_handler = model.next_handler;
    rsx! {
        div {
            class: CLASS,
            TierStepper {
                label,
                previous_handler,
                next_handler,
            }
        }
    }
}

assert_component!(TierSelector);
