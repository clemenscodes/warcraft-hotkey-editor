use super::view::AlternativeStateHeaderLabelColumnView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct AlternativeStateHeaderLabelColumnModel {
    pub text: Option<String>,
}

impl From<&AlternativeStateHeaderLabelColumnView> for AlternativeStateHeaderLabelColumnModel {
    fn from(view: &AlternativeStateHeaderLabelColumnView) -> Self {
        let AlternativeStateHeaderLabelColumnView { text } = view.clone();
        Self { text }
    }
}

impl Layer for AlternativeStateHeaderLabelColumnModel {
    type Layer = PresentationLayer;
}

impl Model for AlternativeStateHeaderLabelColumnModel {
    type View = AlternativeStateHeaderLabelColumnView;
}
