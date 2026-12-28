pub mod components;
mod model;
mod view;

pub use view::HelpWorkflowSectionView;
mod style;

use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::help_dialog::components::help_guide::components::help_body::components::section_title::SectionTitle;
use components::help_callout::HelpCallout;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::HelpWorkflowSectionModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn HelpWorkflowSection(props: HelpWorkflowSectionView) -> Element {
    let model = HelpWorkflowSectionModel::from(&props);
    let steps = model.steps;
    rsx! {
        section {
            class: CLASS,
            SectionTitle {
                title: "The workflow",
            }
            HelpCallout {
                steps,
            }
        }
    }
}

assert_component!(HelpWorkflowSection);
