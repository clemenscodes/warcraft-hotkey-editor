mod model;
mod view;

pub use view::WeaponTypeRowView;

use crate::components::app::components::shell::components::editor_page::components::unit_detail_trigger::components::detail_dialog::components::unit_detail_dialog_body::components::statistics_panel::components::figure_row::FigureRow;
use dioxus::prelude::{Element, component, rsx};
use model::WeaponTypeRowModel;
use tw_macro::assert_component;

const LABEL_TEXT: &str = "Attack Type";

#[component]
pub fn WeaponTypeRow(props: WeaponTypeRowView) -> Element {
    let model = WeaponTypeRowModel::from(&props);
    let value = model.value;
    rsx! {
        FigureRow {
            label: LABEL_TEXT,
            value,
        }
    }
}

assert_component!(WeaponTypeRow);
