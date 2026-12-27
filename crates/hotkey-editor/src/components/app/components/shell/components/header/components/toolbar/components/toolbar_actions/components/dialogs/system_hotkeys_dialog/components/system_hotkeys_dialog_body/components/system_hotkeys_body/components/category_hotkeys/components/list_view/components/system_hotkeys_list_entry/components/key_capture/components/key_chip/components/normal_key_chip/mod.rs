mod model;
mod view;

pub use view::NormalKeyChipView;
mod style;

use crate::components::app::components::shell::components::tooltip::Tooltip;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::NormalKeyChipModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn NormalKeyChip(props: NormalKeyChipModel) -> Element {
    let label = props.label;
    let onclick = props.onclick;
    let text = props.tooltip_text;
    let tooltip_position = props.tooltip_placement;
    rsx! {
        button {
            class: CLASS,
            r#type: "button",
            onclick,
            {label}
            Tooltip {
                text,
                tooltip_position,
            }
        }
    }
}

assert_component!(NormalKeyChip);
