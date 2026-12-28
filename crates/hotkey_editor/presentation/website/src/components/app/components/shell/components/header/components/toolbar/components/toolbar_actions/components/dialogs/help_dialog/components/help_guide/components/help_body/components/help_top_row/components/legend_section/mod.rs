pub mod components;
mod model;
mod view;

pub use view::LegendSectionView;
mod style;

use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::help_dialog::components::help_guide::components::help_body::components::section_title::SectionTitle;
use components::help_legend::HelpLegend;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::LegendSectionModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn LegendSection(props: LegendSectionView) -> Element {
    let model = LegendSectionModel::from(&props);
    let rows = model.rows;
    rsx! {
        section {
            class: CLASS,
            SectionTitle {
                title: "Button legend",
            }
            HelpLegend {
                rows,
            }
        }
    }
}

assert_component!(LegendSection);
