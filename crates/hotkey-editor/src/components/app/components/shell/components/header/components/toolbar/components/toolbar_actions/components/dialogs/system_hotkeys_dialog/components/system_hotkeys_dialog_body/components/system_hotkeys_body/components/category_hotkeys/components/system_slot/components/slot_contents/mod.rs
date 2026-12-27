mod model;
mod view;

pub use view::SlotContentsView;

use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::system_hotkeys_dialog::components::system_hotkeys_dialog_body::components::system_slot_key::SystemSlotKey;
use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::system_hotkeys_dialog::components::system_hotkeys_dialog_body::components::system_hotkeys_body::components::category_hotkeys::components::system_slot_label::SystemSlotLabel;
use crate::components::app::components::shell::components::tooltip::Tooltip;
use dioxus::prelude::{Element, component, rsx};
use model::SlotContentsModel;
use tw_macro::assert_component;

#[component]
pub fn SlotContents(props: SlotContentsModel) -> Element {
    if props.drag_state {
        return rsx! {};
    }
    let slot_label = props.slot_label;
    let key_label = props.key_label;
    let conflict = props.conflict;
    let tooltip_text = props.tooltip_text;
    let tooltip_placement = props.tooltip_placement;
    rsx! {
        SystemSlotLabel {
            text: slot_label,
        }
        SystemSlotKey {
            label: key_label,
            conflict,
        }
        Tooltip {
            text: tooltip_text,
            tooltip_position: tooltip_placement,
        }
    }
}

assert_component!(SlotContents);
