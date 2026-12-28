pub mod components;
mod model;
mod view;

pub use view::KeyChipView;

use components::conflict_key_chip::ConflictKeyChip;
use components::normal_key_chip::NormalKeyChip;
use dioxus::prelude::{Element, component, rsx};
use model::KeyChipModel;
use tw_macro::assert_component;

#[component]
pub fn KeyChip(props: KeyChipView) -> Element {
    let model = KeyChipModel::from(&props);
    if model.conflict {
        let label = model.label.clone();
        let click_handler = model.click_handler;
        let tooltip_text = model.tooltip_text.clone();
        let tooltip_position = model.tooltip_position;
        return rsx! {
            ConflictKeyChip {
                label,
                click_handler,
                tooltip_text,
                tooltip_position,
            }
        };
    }
    let label = model.label.clone();
    let click_handler = model.click_handler;
    let tooltip_text = model.tooltip_text.clone();
    let tooltip_position = model.tooltip_position;
    rsx! {
        NormalKeyChip {
            label,
            click_handler,
            tooltip_text,
            tooltip_position,
        }
    }
}

assert_component!(KeyChip);
