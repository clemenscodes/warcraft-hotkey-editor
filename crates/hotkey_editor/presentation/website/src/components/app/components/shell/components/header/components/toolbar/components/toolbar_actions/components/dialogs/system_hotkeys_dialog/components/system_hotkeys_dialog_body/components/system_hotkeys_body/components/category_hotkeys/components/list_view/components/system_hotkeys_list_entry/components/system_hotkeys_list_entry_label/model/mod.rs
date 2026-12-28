use super::view::SystemHotkeysListEntryLabelView;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Clone, PartialEq)]
pub struct SystemHotkeysListEntryLabelModel {
    pub text: String,
}

impl From<&SystemHotkeysListEntryLabelView> for SystemHotkeysListEntryLabelModel {
    fn from(view: &SystemHotkeysListEntryLabelView) -> Self {
        let SystemHotkeysListEntryLabelView { text } = view.clone();
        Self { text }
    }
}

impl Layer for SystemHotkeysListEntryLabelModel {
    type Layer = PresentationLayer;
}

impl Model for SystemHotkeysListEntryLabelModel {
    type View = SystemHotkeysListEntryLabelView;
}
