mod model;
mod view;

pub use view::AttackTypeRowView;

use crate::components::app::components::shell::components::editor_page::components::unit_detail_trigger::components::unit_detail_dialog::components::unit_detail_dialog_body::components::unit_stats_panel::components::stat_row::StatRow;
use dioxus::prelude::{Element, component, rsx};
use model::AttackTypeRowModel;
use tw_macro::assert_component;

const LABEL_TEXT: &str = "Attack Type";

#[component]
pub fn AttackTypeRow(props: AttackTypeRowModel) -> Element {
    let value = props.value;
    rsx! {
        StatRow {
            label: LABEL_TEXT,
            value,
        }
    }
}

assert_component!(AttackTypeRow);
