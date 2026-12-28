pub mod components;
mod model;
mod view;

pub use view::KeyPickerColumnView;
mod style;

use components::key_picker_row::KeyPickerRow;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::KeyPickerColumnModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn KeyPickerColumn(props: KeyPickerColumnView) -> Element {
    let model = KeyPickerColumnModel::from(&props);
    let rows = model.rows;
    let pick_handler = model.pick_handler;
    rsx! {
        div {
            class: CLASS,
            for keys in rows {
                KeyPickerRow {
                    keys,
                    pick_handler,
                }
            }
        }
    }
}

assert_component!(KeyPickerColumn);
