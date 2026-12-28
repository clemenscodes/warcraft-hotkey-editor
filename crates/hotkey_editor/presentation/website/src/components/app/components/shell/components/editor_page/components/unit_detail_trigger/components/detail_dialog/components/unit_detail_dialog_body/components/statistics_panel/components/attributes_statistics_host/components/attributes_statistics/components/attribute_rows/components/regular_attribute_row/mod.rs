mod model;
mod view;

pub use view::RegularAttributeRowView;
mod style;

use crate::components::app::components::shell::components::editor_page::components::unit_detail_trigger::components::detail_dialog::components::unit_detail_dialog_body::components::statistics_panel::components::attributes_statistics_host::components::attributes_statistics::components::attribute_rows::components::main_attribute_label::MainAttributeLabel;
use crate::components::app::components::shell::components::editor_page::components::unit_detail_trigger::components::detail_dialog::components::unit_detail_dialog_body::components::statistics_panel::components::gain_figure::GainFigure;
use crate::components::app::components::shell::components::editor_page::components::unit_detail_trigger::components::detail_dialog::components::unit_detail_dialog_body::components::statistics_panel::components::value_figure::ValueFigure;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::RegularAttributeRowModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn RegularAttributeRow(props: RegularAttributeRowView) -> Element {
    let model = RegularAttributeRowModel::from(&props);
    let statistic = model.statistic;
    let growth = model.growth;
    let label = model.label;
    rsx! {
        div {
            class: CLASS,
            MainAttributeLabel {
                text: label,
            }
            ValueFigure {
                value: statistic,
            }
            GainFigure {
                value: growth,
            }
        }
    }
}

assert_component!(RegularAttributeRow);
