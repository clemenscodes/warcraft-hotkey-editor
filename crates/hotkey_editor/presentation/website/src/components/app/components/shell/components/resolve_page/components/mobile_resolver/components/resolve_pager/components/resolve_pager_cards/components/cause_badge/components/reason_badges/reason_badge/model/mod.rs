use super::view::ReasonBadgeView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct ReasonBadgeModel {
    pub label: String,
}

impl From<&ReasonBadgeView> for ReasonBadgeModel {
    fn from(view: &ReasonBadgeView) -> Self {
        let ReasonBadgeView { label } = view.clone();
        Self { label }
    }
}

impl Layer for ReasonBadgeModel {
    type Layer = PresentationLayer;
}

impl Model for ReasonBadgeModel {
    type View = ReasonBadgeView;
}
