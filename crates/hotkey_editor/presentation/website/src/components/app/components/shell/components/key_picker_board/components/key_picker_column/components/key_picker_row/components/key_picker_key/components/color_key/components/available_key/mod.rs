mod model;
mod view;

pub use view::AvailableKeyView;
mod style;

use super::keycap_label::KeycapLabel;
use crate::components::app::components::shell::components::tooltip::Tooltip;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::AvailableKeyModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn AvailableKey(props: AvailableKeyView) -> Element {
    let model = AvailableKeyModel::from(&props);
    let AvailableKeyModel {
        label,
        lock_state,
        click_handler,
        tooltip_text,
        tooltip_position,
        tooltip_anchor,
    } = model;
    rsx! {
        button {
            class: CLASS,
            r#type: "button",
            disabled: lock_state,
            onclick: click_handler,
            KeycapLabel {
                label,
            }
            Tooltip {
                text: tooltip_text,
                tooltip_position: tooltip_position,
                anchor: tooltip_anchor,
            }
        }
    }
}

assert_component!(AvailableKey);
