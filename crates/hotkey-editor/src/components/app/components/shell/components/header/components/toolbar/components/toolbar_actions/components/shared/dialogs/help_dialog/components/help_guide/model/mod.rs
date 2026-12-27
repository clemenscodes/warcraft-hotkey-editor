use super::view::HelpGuideView;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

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

impl ddd::Layered for HelpGuideModel {
    type Layer = ddd::PresentationLayer;
}

impl ddd::Model for HelpGuideModel {
    type View = HelpGuideView;
}
