use dioxus::prelude::Props;
use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::system_hotkeys_dialog::components::system_hotkeys_dialog_body::components::system_hotkeys_body::components::category_hotkeys::components::inventory_hotkeys_view::components::inventory_grid::InventoryFilledSlotEntry;
use domain_driven_design_core::view::View;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::layer::Layer;

#[derive(Props, Clone, PartialEq)]
pub struct InventorySlotView {
    pub(crate) content_entry: InventoryFilledSlotEntry,
}

impl Layer for InventorySlotView {
    type Layer = PresentationLayer;
}

impl View for InventorySlotView {}
