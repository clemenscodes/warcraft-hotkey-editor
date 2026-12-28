use super::view::ConflictSlotKeyView;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Clone, PartialEq)]
pub struct ConflictSlotKeyModel {
    pub label: String,
}

impl From<&ConflictSlotKeyView> for ConflictSlotKeyModel {
    fn from(view: &ConflictSlotKeyView) -> Self {
        let ConflictSlotKeyView { label } = view.clone();
        Self { label }
    }
}

impl Layer for ConflictSlotKeyModel {
    type Layer = PresentationLayer;
}

impl Model for ConflictSlotKeyModel {
    type View = ConflictSlotKeyView;
}
