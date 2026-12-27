use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::shared::dialogs::system_hotkeys_dialog::components::system_hotkeys_dialog_body::components::system_hotkeys_body::components::category_hotkeys::components::inventory_hotkeys_view::components::inventory_grid::InventoryFilledSlotEntry;
use stack_domain_driven_design_core::view::View;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::layer::Layer;

#[derive(Clone, PartialEq)]
pub struct InventorySlotView {
    pub(crate) filled: Option<InventoryFilledSlotEntry>,
}

impl Layer for InventorySlotView {
    type Layer = PresentationLayer;
}

impl View for InventorySlotView {}
