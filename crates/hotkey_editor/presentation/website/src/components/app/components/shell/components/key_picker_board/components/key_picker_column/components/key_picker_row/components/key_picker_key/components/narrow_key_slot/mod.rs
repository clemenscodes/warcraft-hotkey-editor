mod model;
mod view;

pub use view::NarrowKeySlotView;
mod style;

use crate::components::app::components::shell::components::key_picker_board::components::key_picker_column::components::key_picker_row::components::key_picker_key::components::color_key::ColorKey;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::NarrowKeySlotModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn NarrowKeySlot(props: NarrowKeySlotView) -> Element {
    let model = NarrowKeySlotModel::from(&props);
    let state = model.state;
    let label = model.label;
    let lock_state = model.lock_state;
    let click_handler = model.click_handler;
    let tooltip_text = model.tooltip_text;
    let tooltip_position = model.tooltip_position;
    let tooltip_anchor = model.tooltip_anchor;
    rsx! {
        div {
            class: CLASS,
            ColorKey {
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

assert_component!(NarrowKeySlot);
