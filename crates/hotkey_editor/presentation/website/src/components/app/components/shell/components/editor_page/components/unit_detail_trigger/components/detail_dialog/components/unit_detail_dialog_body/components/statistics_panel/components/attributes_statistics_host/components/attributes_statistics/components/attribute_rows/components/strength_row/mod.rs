mod model;
mod presentation;
mod view;

pub use view::StrengthRowView;

use crate::components::app::components::shell::components::editor_page::components::unit_detail_trigger::components::detail_dialog::components::unit_detail_dialog_body::components::statistics_panel::components::attributes_statistics_host::components::attributes_statistics::components::attribute_rows::components::primary_attribute_row::PrimaryAttributeRow;
use crate::components::app::components::shell::components::editor_page::components::unit_detail_trigger::components::detail_dialog::components::unit_detail_dialog_body::components::statistics_panel::components::attributes_statistics_host::components::attributes_statistics::components::attribute_rows::components::regular_attribute_row::RegularAttributeRow;
use dioxus::prelude::{Element, component, rsx};
use model::StrengthRowModel;
use presentation::{StrengthRowPresentation, use_strength_row};
use tw_macro::assert_component;

#[component]
pub fn StrengthRow(props: StrengthRowView) -> Element {
    let model = StrengthRowModel::from(&props);
    let StrengthRowPresentation {
        statistic,
        growth,
        label,
    } = use_strength_row(&model);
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

assert_component!(StrengthRow);
