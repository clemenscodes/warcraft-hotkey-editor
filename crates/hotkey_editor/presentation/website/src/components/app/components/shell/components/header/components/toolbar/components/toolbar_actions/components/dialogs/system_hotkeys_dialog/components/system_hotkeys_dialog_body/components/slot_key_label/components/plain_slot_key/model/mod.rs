use super::view::PlainSlotKeyView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct PlainSlotKeyModel {
    pub label: String,
}

impl From<&PlainSlotKeyView> for PlainSlotKeyModel {
    fn from(view: &PlainSlotKeyView) -> Self {
        let PlainSlotKeyView { label } = view.clone();
        Self { label }
    }
}

impl Layer for PlainSlotKeyModel {
    type Layer = PresentationLayer;
}

impl Model for PlainSlotKeyModel {
    type View = PlainSlotKeyView;
}
