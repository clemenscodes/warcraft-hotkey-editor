use super::view::InventorySlotView;
use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::system_hotkeys_dialog::components::system_hotkeys_dialog_body::components::system_hotkeys_body::components::category_hotkeys::components::inventory_hotkeys_view::components::inventory_grid::InventoryFilledSlotEntry;
use domain_driven_design_application::model::Model;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::layer::Layer;

#[derive(Clone, PartialEq)]
pub struct InventorySlotModel {
    pub(crate) content_entry: InventoryFilledSlotEntry,
}

impl From<&InventorySlotView> for InventorySlotModel {
    fn from(view: &InventorySlotView) -> Self {
        let InventorySlotView { content_entry } = view.clone();
        Self { content_entry }
    }
}

impl Layer for InventorySlotModel {
    type Layer = PresentationLayer;
}

impl Model for InventorySlotModel {
    type View = InventorySlotView;
}
