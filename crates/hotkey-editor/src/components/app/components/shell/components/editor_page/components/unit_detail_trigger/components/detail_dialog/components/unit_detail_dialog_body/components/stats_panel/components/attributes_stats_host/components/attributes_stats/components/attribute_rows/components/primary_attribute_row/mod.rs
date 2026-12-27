mod model;
mod view;

pub use view::PrimaryAttributeRowView;
mod style;

use crate::components::app::components::shell::components::editor_page::components::unit_detail_trigger::components::detail_dialog::components::unit_detail_dialog_body::components::stats_panel::components::attributes_stats_host::components::attributes_stats::components::attribute_rows::components::main_attribute_label::MainAttributeLabel;
use crate::components::app::components::shell::components::editor_page::components::unit_detail_trigger::components::detail_dialog::components::unit_detail_dialog_body::components::stats_panel::components::gain_figure::GainFigure;
use crate::components::app::components::shell::components::editor_page::components::unit_detail_trigger::components::detail_dialog::components::unit_detail_dialog_body::components::stats_panel::components::value_figure::ValueFigure;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::PrimaryAttributeRowModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn PrimaryAttributeRow(props: PrimaryAttributeRowModel) -> Element {
    let statistic = props.statistic;
    let growth = props.growth;
    let label = props.label;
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

assert_component!(PrimaryAttributeRow);
