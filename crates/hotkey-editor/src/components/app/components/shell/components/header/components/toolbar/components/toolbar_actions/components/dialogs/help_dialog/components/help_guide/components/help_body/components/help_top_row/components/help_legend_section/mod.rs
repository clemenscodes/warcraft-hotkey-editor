pub mod components;
mod model;
mod view;

pub use view::HelpLegendSectionView;
mod style;

use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::help_dialog::components::help_guide::components::help_body::components::help_section_title::HelpSectionTitle;
use components::help_legend::HelpLegend;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::HelpLegendSectionModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn HelpLegendSection(props: HelpLegendSectionModel) -> Element {
    let rows = props.rows;
    rsx! {
        section {
            class: CLASS,
            HelpSectionTitle {
                title: "Button legend",
            }
            HelpLegend {
                rows,
            }
        }
    }
}

assert_component!(HelpLegendSection);
