mod model;
mod presentation;
mod view;

pub use view::AgilityRowView;

use crate::components::app::components::shell::components::editor_page::components::unit_detail_trigger::components::detail_dialog::components::unit_detail_dialog_body::components::statistics_panel::components::attributes_statistics_host::components::attributes_statistics::components::attribute_rows::components::primary_attribute_row::PrimaryAttributeRow;
use crate::components::app::components::shell::components::editor_page::components::unit_detail_trigger::components::detail_dialog::components::unit_detail_dialog_body::components::statistics_panel::components::attributes_statistics_host::components::attributes_statistics::components::attribute_rows::components::regular_attribute_row::RegularAttributeRow;
use dioxus::prelude::{Element, component, rsx};
use model::AgilityRowModel;
use presentation::{AgilityRowPresentation, use_agility_row};
use tw_macro::assert_component;

#[component]
pub fn AgilityRow(props: AgilityRowView) -> Element {
    let model = AgilityRowModel::from(&props);
    let AgilityRowPresentation {
        statistic,
        growth,
        label,
    } = use_agility_row(&model);
    if model.priority_state {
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

assert_component!(AgilityRow);
