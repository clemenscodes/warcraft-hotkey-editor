pub mod components;
mod model;
mod view;

pub use view::HelpCalloutView;
mod style;

use components::help_workflow::HelpWorkflow;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::HelpCalloutModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn HelpCallout(props: HelpCalloutView) -> Element {
    let model = HelpCalloutModel::from(&props);
    let steps = model.steps;
    rsx! {
        div {
            class: CLASS,
            HelpWorkflow {
                steps,
            }
        }
    }
}

assert_component!(HelpCallout);
