mod model;
mod presentation;
mod view;

pub use view::InventoryDragOverlayView;
mod style;

use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::system_hotkeys_dialog::components::system_hotkeys_dialog_body::components::slot_key_label::SlotKeyLabel;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use presentation::use_inventory_drag_overlay;
use model::InventoryDragOverlayModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn InventoryDragOverlay(props: InventoryDragOverlayView) -> Element {
    let model = InventoryDragOverlayModel::from(&props);
    let Some(view) = use_inventory_drag_overlay(&model) else {
        return rsx! {};
    };
    let tooltip_position = view.tooltip_position;
    let label = view.label;
    let conflict = false;
    rsx! {
        div {
            class: CLASS,
            style: tooltip_position,
            SlotKeyLabel {
                label,
                conflict,
            }
        }
    }
}

assert_component!(InventoryDragOverlay);
