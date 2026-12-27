use super::view::HelpGuideView;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Clone, PartialEq, Default)]
pub struct HelpGuideModel;

impl From<&HelpGuideView> for HelpGuideModel {
    fn from(_view: &HelpGuideView) -> Self {
        Self
    }
}

impl Layer for HelpGuideModel {
    type Layer = PresentationLayer;
}

impl Model for HelpGuideModel {
    type View = HelpGuideView;
}
