pub mod components;
mod model;
mod view;

pub use view::HelpWorkflowView;
mod style;

use components::help_workflow_step::HelpWorkflowStep;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::HelpWorkflowModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn HelpWorkflow(props: HelpWorkflowView) -> Element {
    let model = HelpWorkflowModel::from(&props);
    rsx! {
        ol {
            class: CLASS,
            for (index, segments) in model.steps.iter().copied().enumerate() {
                HelpWorkflowStep {
                    key: "{index}",
                    segments,
                }
            }
        }
    }
}

assert_component!(HelpWorkflow);
