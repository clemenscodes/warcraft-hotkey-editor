mod model;
mod view;

pub use view::ConflictKeyChipView;
mod style;

use crate::components::app::components::shell::components::tooltip::Tooltip;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::ConflictKeyChipModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn ConflictKeyChip(props: ConflictKeyChipView) -> Element {
    let model = ConflictKeyChipModel::from(&props);
    let label = model.label;
    let click_handler = model.click_handler;
    let text = model.tooltip_text;
    let tooltip_position = model.tooltip_position;
    rsx! {
        button {
            class: CLASS,
            r#type: "button",
            onclick: click_handler,
            {label}
            Tooltip {
                text,
                tooltip_position,
            }
        }
    }
}

assert_component!(ConflictKeyChip);
