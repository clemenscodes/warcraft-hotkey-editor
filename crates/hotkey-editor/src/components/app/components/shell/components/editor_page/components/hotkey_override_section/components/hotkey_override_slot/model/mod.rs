use super::view::HotkeyOverrideSlotView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use keybind_application::slot::detail::SlotDetail;
use keybind_core_slot::SlotIdentity;
use std::rc::Rc;

#[derive(Props, Clone, PartialEq)]
pub struct HotkeyOverrideSlotModel {
    pub detail: Option<SlotDetail>,
    pub active_container_slots: Rc<[SlotIdentity]>,
}

impl From<&HotkeyOverrideSlotView> for HotkeyOverrideSlotModel {
    fn from(view: &HotkeyOverrideSlotView) -> Self {
        let HotkeyOverrideSlotView {
            detail,
            active_container_slots,
        } = view.clone();
        Self {
            detail,
            active_container_slots,
        }
    }
}

impl Layer for HotkeyOverrideSlotModel {
    type Layer = PresentationLayer;
}

impl Model for HotkeyOverrideSlotModel {
    type View = HotkeyOverrideSlotView;
}
