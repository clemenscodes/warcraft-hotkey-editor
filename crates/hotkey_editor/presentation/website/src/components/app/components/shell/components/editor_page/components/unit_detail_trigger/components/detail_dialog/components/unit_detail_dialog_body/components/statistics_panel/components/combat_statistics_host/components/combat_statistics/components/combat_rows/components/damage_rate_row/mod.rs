mod model;
mod view;

pub use view::DamageRateRowView;

use crate::components::app::components::shell::components::editor_page::components::unit_detail_trigger::components::detail_dialog::components::unit_detail_dialog_body::components::statistics_panel::components::figure_row::FigureRow;
use dioxus::prelude::{Element, component, rsx};
use model::DamageRateRowModel;
use tw_macro::assert_component;

const LABEL_TEXT: &str = "Damage per Second";

#[component]
pub fn DamageRateRow(props: DamageRateRowView) -> Element {
    let model = DamageRateRowModel::from(&props);
    let content = model.value.map(|value| {
        rsx! {
            FigureRow {
                label: LABEL_TEXT,
                value,
            }
        }
    });
    rsx! {
        {content}
    }
}

assert_component!(DamageRateRow);
