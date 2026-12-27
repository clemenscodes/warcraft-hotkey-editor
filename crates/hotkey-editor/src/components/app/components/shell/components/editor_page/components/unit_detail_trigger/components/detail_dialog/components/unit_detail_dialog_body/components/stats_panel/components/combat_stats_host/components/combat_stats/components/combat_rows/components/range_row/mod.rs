mod model;
mod view;

pub use view::RangeRowView;

use crate::components::app::components::shell::components::editor_page::components::unit_detail_trigger::components::detail_dialog::components::unit_detail_dialog_body::components::stats_panel::components::figure_row::FigureRow;
use dioxus::prelude::{Element, component, rsx};
use model::RangeRowModel;
use tw_macro::assert_component;

const LABEL_TEXT: &str = "Range";

#[component]
pub fn RangeRow(props: RangeRowModel) -> Element {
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

assert_component!(RangeRow);
