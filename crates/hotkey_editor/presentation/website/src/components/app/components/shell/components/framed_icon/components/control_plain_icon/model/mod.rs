use super::view::ControlPlainIconView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct ControlPlainIconModel {
    pub source: Option<String>,
    pub alternative: String,
}

impl From<&ControlPlainIconView> for ControlPlainIconModel {
    fn from(view: &ControlPlainIconView) -> Self {
        let ControlPlainIconView {
            source,
            alternative,
        } = view.clone();
        Self {
            source,
            alternative,
        }
    }
}

impl Layer for ControlPlainIconModel {
    type Layer = PresentationLayer;
}

impl Model for ControlPlainIconModel {
    type View = ControlPlainIconView;
}
