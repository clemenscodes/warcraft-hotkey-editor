pub mod components;
mod model;
mod view;

pub use view::HelpTopRowView;
mod style;

use components::help_workflow_section::HelpWorkflowSection;
use components::legend_section::LegendSection;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::HelpTopRowModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn HelpTopRow(props: HelpTopRowView) -> Element {
    let model = HelpTopRowModel::from(&props);
    let content = model.content;
    let steps = content.workflow();
    let rows = content.legend();
    rsx! {
        div {
            class: CLASS,
            HelpWorkflowSection {
                steps,
            }
            LegendSection {
                rows,
            }
        }
    }
}

assert_component!(HelpTopRow);
