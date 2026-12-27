mod model;
mod view;

pub use view::EvasionRowView;

use crate::components::app::components::shell::components::editor_page::components::unit_detail_trigger::components::detail_dialog::components::unit_detail_dialog_body::components::stats_panel::components::figure_row::FigureRow;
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
        FigureRow {
            label: LABEL_TEXT,
            value,
        }
    }
}

assert_component!(EvasionRow);
