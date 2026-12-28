use super::view::HotkeyAlternativePositionPickerDialogBodyView;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use keybind_core_slot::SlotIdentity;
use std::rc::Rc;
use warcraft_core_identity::ObjectIdentity;

#[derive(Clone, PartialEq)]
pub struct HotkeyAlternativePositionPickerDialogBodyModel {
    pub object_identity: ObjectIdentity,
    pub picker_slots: Rc<[SlotIdentity]>,
}

impl From<&HotkeyAlternativePositionPickerDialogBodyView>
    for HotkeyAlternativePositionPickerDialogBodyModel
{
    fn from(view: &HotkeyAlternativePositionPickerDialogBodyView) -> Self {
        let HotkeyAlternativePositionPickerDialogBodyView {
            object_identity,
            picker_slots,
        } = view.clone();
        Self {
            object_identity,
            picker_slots,
        }
    }
}

impl Layer for HotkeyAlternativePositionPickerDialogBodyModel {
    type Layer = PresentationLayer;
}

impl Model for HotkeyAlternativePositionPickerDialogBodyModel {
    type View = HotkeyAlternativePositionPickerDialogBodyView;
}
