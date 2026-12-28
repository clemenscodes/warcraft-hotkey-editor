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
pub fn NormalKeyChip(props: NormalKeyChipView) -> Element {
    let model = NormalKeyChipModel::from(&props);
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

assert_component!(NormalKeyChip);
