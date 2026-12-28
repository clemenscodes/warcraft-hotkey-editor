use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use keybind_application::slot::detail::SlotDetail;
use keybind_core_slot::SlotIdentity;
use std::rc::Rc;

#[derive(Props, Clone, PartialEq)]
pub struct HotkeyOverrideSlotView {
    pub detail: Option<SlotDetail>,
    pub active_container_slots: Rc<[SlotIdentity]>,
}

impl Layer for HotkeyOverrideSlotView {
    type Layer = PresentationLayer;
}

impl View for HotkeyOverrideSlotView {}
