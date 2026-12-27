pub mod components;
mod model;
mod presentation;
mod view;

pub use view::HelpLegendRowView;
mod style;

use components::help_legend_description::HelpLegendDescription;
use components::help_legend_icon::HelpLegendIcon;
use components::help_legend_label::HelpLegendLabel;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::HelpLegendRowModel;
use presentation::HelpLegendRowPresentation;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn HelpLegendRow(props: HelpLegendRowModel) -> Element {
    let HelpLegendRowPresentation {
        icon,
        label,
        description,
    } = HelpLegendRowPresentation::from(&props);
    rsx! {
        li {
            class: CLASS,
            HelpLegendIcon {
                icon,
            }
            span {


                HelpLegendLabel {
                    label,
                }
                HelpLegendDescription {
                    description,
                }
            }
        }
    }
}

assert_component!(HelpLegendRow);
