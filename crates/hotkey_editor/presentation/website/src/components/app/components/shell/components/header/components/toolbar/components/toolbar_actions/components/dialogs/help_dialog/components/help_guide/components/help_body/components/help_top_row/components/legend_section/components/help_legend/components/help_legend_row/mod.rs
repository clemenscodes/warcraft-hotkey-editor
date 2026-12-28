pub mod components;
mod model;
mod presentation;
mod view;

pub use view::HelpLegendRowView;
mod style;

use components::help_legend_label::HelpLegendLabel;
use components::icon_sample::IconSample;
use components::legend_description::LegendDescription;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::HelpLegendRowModel;
use presentation::HelpLegendRowPresentation;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn HelpLegendRow(props: HelpLegendRowView) -> Element {
    let model = HelpLegendRowModel::from(&props);
    let HelpLegendRowPresentation {
        icon,
        label,
        description,
    } = HelpLegendRowPresentation::from(&model);
    rsx! {
        li {
            class: CLASS,
            IconSample {
                icon,
            }
            span {


                HelpLegendLabel {
                    label,
                }
                LegendDescription {
                    description,
                }
            }
        }
    }
}

assert_component!(HelpLegendRow);
