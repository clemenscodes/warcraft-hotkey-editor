use super::view::HotkeyOverrideSlotView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::slot::SlotIdentity;
use hotkey_editor_application::slot::detail::SlotDetail;
use std::sync::Arc;

#[derive(Clone, PartialEq)]
pub struct HotkeyOverrideSlotModel {
    pub detail: Option<SlotDetail>,
    pub active_container_slots: Arc<[SlotIdentity]>,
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
