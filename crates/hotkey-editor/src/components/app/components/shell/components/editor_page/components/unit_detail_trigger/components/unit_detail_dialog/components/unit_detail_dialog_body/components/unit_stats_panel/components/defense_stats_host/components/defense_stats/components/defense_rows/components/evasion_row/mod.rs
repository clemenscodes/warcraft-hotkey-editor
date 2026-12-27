mod model;
mod view;

pub use view::EvasionRowView;

use crate::components::app::components::shell::components::editor_page::components::unit_detail_trigger::components::unit_detail_dialog::components::unit_detail_dialog_body::components::unit_stats_panel::components::stat_row::StatRow;
use dioxus::prelude::{Element, component, rsx};
use model::EvasionRowModel;
use tw_macro::assert_component;

const LABEL_TEXT: &str = "Evasion";

#[component]
pub fn EvasionRow(props: EvasionRowModel) -> Element {
    let value = props.value;
    if value.is_zero() {
        return rsx! {};
    }
    rsx! {
        StatRow {
            label: LABEL_TEXT,
            value,
        }
    }
}

assert_component!(EvasionRow);
