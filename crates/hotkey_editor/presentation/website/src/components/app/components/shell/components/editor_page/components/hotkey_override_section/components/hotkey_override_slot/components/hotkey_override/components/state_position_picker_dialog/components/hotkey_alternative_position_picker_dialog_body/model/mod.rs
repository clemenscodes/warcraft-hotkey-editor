use super::view::HotkeyAlternativePositionPickerDialogBodyView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::identity::ObjectIdentity;
use hotkey_editor_application::slot::SlotIdentity;
use std::sync::Arc;

#[derive(Clone, PartialEq)]
pub struct HotkeyAlternativePositionPickerDialogBodyModel {
    pub object_identity: ObjectIdentity,
    pub picker_slots: Arc<[SlotIdentity]>,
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
