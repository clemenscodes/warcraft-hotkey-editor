use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::system_hotkeys_dialog::components::system_hotkeys_dialog_body::components::system_hotkeys_body::components::category_hotkeys::components::inventory_hotkeys_view::components::inventory_grid::InventoryDragFollower;
use dioxus::prelude::{Signal, Props};
use domain_driven_design_application::view::View;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::layer::Layer;

#[derive(Props, Clone, PartialEq)]
pub struct InventoryDragOverlayView {
    pub drag_follower: Signal<Option<InventoryDragFollower>>,
}

impl Layer for InventoryDragOverlayView {
    type Layer = PresentationLayer;
}

impl View for InventoryDragOverlayView {}
