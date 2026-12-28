pub mod components;
mod model;
mod view;

pub use view::HelpLegendView;
mod style;

use components::help_legend_row::HelpLegendRow;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::HelpLegendModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn HelpLegend(props: HelpLegendView) -> Element {
    let model = HelpLegendModel::from(&props);
    let rows = model.rows;
    rsx! {
        ul {
            class: CLASS,
            for (index, entry) in rows.iter().copied().enumerate() {
                HelpLegendRow {
                    key: "{index}",
                    entry,
                }
            }
        }
    }
}

assert_component!(HelpLegend);
