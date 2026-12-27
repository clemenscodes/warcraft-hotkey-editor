mod model;
mod view;

pub use view::HitDamageRowView;

use crate::components::app::components::shell::components::editor_page::components::unit_detail_trigger::components::detail_dialog::components::unit_detail_dialog_body::components::stats_panel::components::figure_row::FigureRow;
use dioxus::prelude::{Element, component, rsx};
use model::HitDamageRowModel;
use tw_macro::assert_component;

const LABEL_TEXT: &str = "Damage";

#[component]
pub fn HitDamageRow(props: HitDamageRowModel) -> Element {
    let value = props.value;
    rsx! {
        FigureRow {
            label: LABEL_TEXT,
            value,
        }
    }
}

assert_component!(HitDamageRow);
