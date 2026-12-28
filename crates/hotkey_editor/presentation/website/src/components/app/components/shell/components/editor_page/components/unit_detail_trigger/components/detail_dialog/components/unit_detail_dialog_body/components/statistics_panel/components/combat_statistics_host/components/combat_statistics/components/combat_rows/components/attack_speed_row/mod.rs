mod model;
mod view;

pub use view::AttackSpeedRowView;

use crate::components::app::components::shell::components::editor_page::components::unit_detail_trigger::components::detail_dialog::components::unit_detail_dialog_body::components::statistics_panel::components::figure_row::FigureRow;
use dioxus::prelude::{Element, component, rsx};
use model::AttackSpeedRowModel;
use tw_macro::assert_component;

const LABEL_TEXT: &str = "Attack Speed";

#[component]
pub fn AttackSpeedRow(props: AttackSpeedRowView) -> Element {
    let model = AttackSpeedRowModel::from(&props);
    let value = model.value;
    rsx! {
        FigureRow {
            label: LABEL_TEXT,
            value,
        }
    }
}

assert_component!(AttackSpeedRow);
