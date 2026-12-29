use dioxus::prelude::Props;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;
use hotkey_editor_application::slot::SlotIdentity;
use hotkey_editor_application::slot::detail::SlotDetail;
use std::sync::Arc;

#[derive(Props, Clone, PartialEq)]
pub struct HotkeyOverrideSlotView {
    pub detail: Option<SlotDetail>,
    pub active_container_slots: Arc<[SlotIdentity]>,
}

impl Layer for HotkeyOverrideSlotView {
    type Layer = PresentationLayer;
}

impl View for HotkeyOverrideSlotView {}
