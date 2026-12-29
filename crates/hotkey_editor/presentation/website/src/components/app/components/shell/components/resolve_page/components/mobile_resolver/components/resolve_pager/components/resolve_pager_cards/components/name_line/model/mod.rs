use super::view::NameLineView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
#[derive(Clone, PartialEq)]
pub struct NameLineModel {
    pub text: String,
    pub link_state: bool,
}

impl From<&NameLineView> for NameLineModel {
    fn from(view: &NameLineView) -> Self {
        let NameLineView { text, link_state } = view.clone();
        Self { text, link_state }
    }
}

impl Layer for NameLineModel {
    type Layer = PresentationLayer;
}

impl Model for NameLineModel {
    type View = NameLineView;
}
