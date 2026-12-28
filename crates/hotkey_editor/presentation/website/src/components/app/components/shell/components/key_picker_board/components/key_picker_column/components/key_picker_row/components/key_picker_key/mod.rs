pub mod components;
mod model;
mod presentation;
mod view;

pub use view::KeyPickerKeyView;

use crate::components::app::components::shell::components::key_picker_board::KeyWidth;
use components::narrow_key_slot::NarrowKeySlot;
use components::wide_key_slot::WideKeySlot;
use dioxus::prelude::{Element, component, rsx};
use model::KeyPickerKeyModel;
use presentation::KeyPickerKeyPresentation;
use tw_macro::assert_component;

#[component]
pub fn KeyPickerKey(props: KeyPickerKeyView) -> Element {
    let model = KeyPickerKeyModel::from(&props);
    let presentation = KeyPickerKeyPresentation::from(&model);
    let state = presentation.state;
    let label = presentation.label;
    let lock_state = presentation.lock_state;
    let click_handler = presentation.click_handler;
    let tooltip_text = presentation.tooltip_text;
    let tooltip_position = presentation.tooltip_position;
    let tooltip_anchor = presentation.tooltip_anchor;
    match presentation.width {
        KeyWidth::Standard => {
            rsx! {
                NarrowKeySlot {
                    state,
                    label,
                    lock_state,
                    click_handler,
                    tooltip_text,
                    tooltip_position,
                    tooltip_anchor,
                }
            }
        }
        KeyWidth::WideKey => {
            rsx! {
                WideKeySlot {
                    state,
                    label,
                    lock_state,
                    click_handler,
                    tooltip_text,
                    tooltip_position,
                    tooltip_anchor,
                }
            }
        }
    }
}

assert_component!(KeyPickerKey);
