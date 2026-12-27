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
pub fn NarrowKeySlot(props: NarrowKeySlotModel) -> Element {
    let state = props.state;
    let label = props.label;
    let lock_state = props.lock_state;
    let onclick = props.onclick;
    let tooltip_text = props.tooltip_text;
    let tooltip_placement = props.tooltip_placement;
    let tooltip_anchor = props.tooltip_anchor;
    rsx! {
        div {
            class: CLASS,
            ColorKey {
                state,
                label,
                lock_state,
                onclick,
                tooltip_text,
                tooltip_placement,
                tooltip_anchor,
            }
        }
    }
}

assert_component!(NarrowKeySlot);
