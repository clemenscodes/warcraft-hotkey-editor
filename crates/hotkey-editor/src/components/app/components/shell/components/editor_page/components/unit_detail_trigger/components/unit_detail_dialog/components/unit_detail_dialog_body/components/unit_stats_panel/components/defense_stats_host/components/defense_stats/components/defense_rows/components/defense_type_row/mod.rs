mod model;
mod view;

pub use view::DefenseTypeRowView;

use crate::components::app::components::shell::components::editor_page::components::unit_detail_trigger::components::unit_detail_dialog::components::unit_detail_dialog_body::components::unit_stats_panel::components::stat_row::StatRow;
use dioxus::prelude::{Element, component, rsx};
use model::DefenseTypeRowModel;
use tw_macro::assert_component;

const LABEL_TEXT: &str = "Defense Type";

#[component]
pub fn DefenseTypeRow(props: DefenseTypeRowModel) -> Element {
    let value = props.value;
    rsx! {
        StatRow {
            label: LABEL_TEXT,
            value,
        }
    }
}

assert_component!(DefenseTypeRow);
