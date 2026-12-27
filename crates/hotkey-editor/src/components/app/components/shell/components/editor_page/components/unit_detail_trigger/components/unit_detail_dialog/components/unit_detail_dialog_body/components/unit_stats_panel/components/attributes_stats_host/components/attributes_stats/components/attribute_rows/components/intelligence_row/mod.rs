mod model;
mod presentation;
mod view;

pub use view::IntelligenceRowView;

use crate::components::app::components::shell::components::editor_page::components::unit_detail_trigger::components::unit_detail_dialog::components::unit_detail_dialog_body::components::unit_stats_panel::components::attributes_stats_host::components::attributes_stats::components::attribute_rows::components::primary_attribute_row::PrimaryAttributeRow;
use crate::components::app::components::shell::components::editor_page::components::unit_detail_trigger::components::unit_detail_dialog::components::unit_detail_dialog_body::components::unit_stats_panel::components::attributes_stats_host::components::attributes_stats::components::attribute_rows::components::regular_attribute_row::RegularAttributeRow;
use dioxus::prelude::{Element, component, rsx};
use model::IntelligenceRowModel;
use presentation::{IntelligenceRowPresentation, use_intelligence_row};
use tw_macro::assert_component;

#[component]
pub fn IntelligenceRow(props: IntelligenceRowModel) -> Element {
    let IntelligenceRowPresentation {
        statistic,
        growth,
        label,
    } = use_intelligence_row(&props);
    if props.is_primary {
        rsx! {
            PrimaryAttributeRow {
                statistic,
                growth,
                label,
            }
        }
    } else {
        rsx! {
            RegularAttributeRow {
                statistic,
                growth,
                label,
            }
        }
    }
}

assert_component!(IntelligenceRow);
