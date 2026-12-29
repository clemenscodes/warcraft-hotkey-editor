use super::view::PortraitIconView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
#[derive(Clone, PartialEq)]
pub struct PortraitIconModel {
    pub source: Option<String>,
    pub alternative: String,
}

impl From<&PortraitIconView> for PortraitIconModel {
    fn from(view: &PortraitIconView) -> Self {
        let PortraitIconView {
            source,
            alternative,
        } = view.clone();
        Self {
            source,
            alternative,
        }
    }
}

impl Layer for PortraitIconModel {
    type Layer = PresentationLayer;
}

impl Model for PortraitIconModel {
    type View = PortraitIconView;
}
