mod model;
mod style;
mod view;

pub use view::FigureRowView;

use crate::components::app::components::shell::components::editor_page::components::unit_detail_trigger::components::detail_dialog::components::unit_detail_dialog_body::components::stats_panel::components::stat_figure::StatFigure;
use crate::components::app::components::shell::components::editor_page::components::unit_detail_trigger::components::detail_dialog::components::unit_detail_dialog_body::components::stats_panel::components::stat_label::StatLabel;
use crate::components::app::components::shell::components::editor_page::components::unit_detail_trigger::components::detail_dialog::components::unit_detail_dialog_body::components::stats_panel::components::value_figure::ValueFigure;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::FigureRowModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn FigureRow<Figure: StatFigure>(props: FigureRowModel<Figure>) -> Element {
    let label = props.label;
    let value = props.value;
    rsx! {
        div {
            class: CLASS,
            StatLabel {
                text: label,
            }
            ValueFigure {
                value,
            }
        }
    }
}

assert_component!(FigureRow);
