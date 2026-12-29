use super::view::SlotKeyLabelView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct SlotKeyLabelModel {
    pub label: String,
    pub conflict: bool,
}

impl From<&SlotKeyLabelView> for SlotKeyLabelModel {
    fn from(view: &SlotKeyLabelView) -> Self {
        let SlotKeyLabelView { label, conflict } = view.clone();
        Self { label, conflict }
    }
}

impl Layer for SlotKeyLabelModel {
    type Layer = PresentationLayer;
}

impl Model for SlotKeyLabelModel {
    type View = SlotKeyLabelView;
}
