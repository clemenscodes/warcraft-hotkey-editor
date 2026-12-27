mod model;
mod view;

pub use view::CurrentKeyView;
mod style;

use super::key_cap_label::KeyCapLabel;
use crate::components::app::components::shell::components::tooltip::Tooltip;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::CurrentKeyModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn CurrentKey(props: CurrentKeyModel) -> Element {
    let CurrentKeyModel {
        label,
        lock_state,
        onclick,
        tooltip_text,
        tooltip_placement,
        tooltip_anchor,
    } = props;
    rsx! {
        button {
            class: CLASS,
            r#type: "button",
            disabled: lock_state,
            onclick,
            KeyCapLabel {
                label,
            }
            Tooltip {
                text: tooltip_text,
                tooltip_position: tooltip_placement,
                anchor: tooltip_anchor,
            }
        }
    }
}

assert_component!(CurrentKey);
