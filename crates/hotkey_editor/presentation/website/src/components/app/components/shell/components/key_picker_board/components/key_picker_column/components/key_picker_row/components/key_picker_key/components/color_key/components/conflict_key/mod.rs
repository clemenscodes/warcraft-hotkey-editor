mod model;
mod view;

pub use view::ConflictKeyView;
mod style;

use super::keycap_label::KeycapLabel;
use crate::components::app::components::shell::components::tooltip::Tooltip;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::ConflictKeyModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn ConflictKey(props: ConflictKeyView) -> Element {
    let model = ConflictKeyModel::from(&props);
    let ConflictKeyModel {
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

assert_component!(ConflictKey);
