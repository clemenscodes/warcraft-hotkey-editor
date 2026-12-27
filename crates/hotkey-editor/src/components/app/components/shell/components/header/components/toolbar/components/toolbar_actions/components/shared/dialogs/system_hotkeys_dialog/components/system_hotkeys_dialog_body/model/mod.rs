use super::view::SystemHotkeysDialogBodyView;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Clone, PartialEq, Default)]
pub struct SystemHotkeysDialogBodyModel;

impl From<&SystemHotkeysDialogBodyView> for SystemHotkeysDialogBodyModel {
    fn from(_view: &SystemHotkeysDialogBodyView) -> Self {
        Self
    }
}

impl Layer for SystemHotkeysDialogBodyModel {
    type Layer = PresentationLayer;
}

impl Model for SystemHotkeysDialogBodyModel {
    type View = SystemHotkeysDialogBodyView;
}

impl ddd::Layered for SystemHotkeysDialogBodyModel {
    type Layer = ddd::PresentationLayer;
}

impl ddd::Model for SystemHotkeysDialogBodyModel {
    type View = SystemHotkeysDialogBodyView;
}
