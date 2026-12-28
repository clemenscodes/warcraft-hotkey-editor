use super::view::KeycapLabelView;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Clone, PartialEq)]
pub struct KeycapLabelModel {
    pub label: String,
}

impl From<&KeycapLabelView> for KeycapLabelModel {
    fn from(view: &KeycapLabelView) -> Self {
        let KeycapLabelView { label } = view.clone();
        Self { label }
    }
}

impl Layer for KeycapLabelModel {
    type Layer = PresentationLayer;
}

impl Model for KeycapLabelModel {
    type View = KeycapLabelView;
}
