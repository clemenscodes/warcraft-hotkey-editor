pub mod components;
mod model;
mod view;

pub use view::KeyPickerRowView;
mod style;

use components::key_picker_key::KeyPickerKey;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::KeyPickerRowModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn KeyPickerRow(props: KeyPickerRowView) -> Element {
    let model = KeyPickerRowModel::from(&props);
    let keys = model.keys;
    let pick_handler = model.pick_handler;
    rsx! {
        div {
            class: CLASS,
            for cell in keys {
                KeyPickerKey {
                    cell,
                    pick_handler,
                }
            }
        }
    }
}

assert_component!(KeyPickerRow);
