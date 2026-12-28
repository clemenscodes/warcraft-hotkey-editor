mod model;
mod view;

pub use view::SlotContentsView;

use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::system_hotkeys_dialog::components::system_hotkeys_dialog_body::components::slot_key_label::SlotKeyLabel;
use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::system_hotkeys_dialog::components::system_hotkeys_dialog_body::components::system_hotkeys_body::components::category_hotkeys::components::system_slot_label::SystemSlotLabel;
use crate::components::app::components::shell::components::tooltip::Tooltip;
use dioxus::prelude::{Element, component, rsx};
use model::SlotContentsModel;
use tw_macro::assert_component;

#[component]
pub fn SlotContents(props: SlotContentsView) -> Element {
    let model = SlotContentsModel::from(&props);
    if model.drag_state {
        return rsx! {};
    }
    let slot_label = model.slot_label;
    let key_label = model.key_label;
    let conflict = model.conflict;
    let tooltip_text = model.tooltip_text;
    let tooltip_position = model.tooltip_position;
    rsx! {
        SystemSlotLabel {
            text: slot_label,
        }
        SlotKeyLabel {
            label: key_label,
            conflict,
        }
        Tooltip {
            text: tooltip_text,
            tooltip_position: tooltip_position,
        }
    }
}

assert_component!(SlotContents);
