use super::view::HelpInlineIconView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct HelpInlineIconModel {
    pub icon: &'static str,
}

impl From<&HelpInlineIconView> for HelpInlineIconModel {
    fn from(view: &HelpInlineIconView) -> Self {
        let HelpInlineIconView { icon } = view.clone();
        Self { icon }
    }
}

impl Layer for HelpInlineIconModel {
    type Layer = PresentationLayer;
}

impl Model for HelpInlineIconModel {
    type View = HelpInlineIconView;
}
