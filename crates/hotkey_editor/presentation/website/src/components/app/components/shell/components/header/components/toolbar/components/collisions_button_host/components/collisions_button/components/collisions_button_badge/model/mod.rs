use super::view::CollisionsButtonBadgeView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct CollisionsButtonBadgeModel {
    pub label: String,
}

impl From<&CollisionsButtonBadgeView> for CollisionsButtonBadgeModel {
    fn from(view: &CollisionsButtonBadgeView) -> Self {
        let CollisionsButtonBadgeView { label } = view.clone();
        Self { label }
    }
}

impl Layer for CollisionsButtonBadgeModel {
    type Layer = PresentationLayer;
}

impl Model for CollisionsButtonBadgeModel {
    type View = CollisionsButtonBadgeView;
}
