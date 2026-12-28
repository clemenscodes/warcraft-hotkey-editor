mod model;
mod style;
mod view;

pub use view::FigureRowView;

use crate::components::app::components::shell::components::editor_page::components::unit_detail_trigger::components::detail_dialog::components::unit_detail_dialog_body::components::statistics_panel::statistic::figure::StatisticFigure;
use crate::components::app::components::shell::components::editor_page::components::unit_detail_trigger::components::detail_dialog::components::unit_detail_dialog_body::components::statistics_panel::components::statistic_label::StatisticLabel;
use crate::components::app::components::shell::components::editor_page::components::unit_detail_trigger::components::detail_dialog::components::unit_detail_dialog_body::components::statistics_panel::components::value_figure::ValueFigure;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::FigureRowModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn FigureRow<Figure: StatisticFigure>(props: FigureRowView<Figure>) -> Element {
    let model = FigureRowModel::from(&props);
    let label = model.label;
    let value = model.value;
    rsx! {
        div {
            class: CLASS,
            StatisticLabel {
                text: label,
            }
            ValueFigure {
                value,
            }
        }
    }
}

assert_component!(FigureRow);
