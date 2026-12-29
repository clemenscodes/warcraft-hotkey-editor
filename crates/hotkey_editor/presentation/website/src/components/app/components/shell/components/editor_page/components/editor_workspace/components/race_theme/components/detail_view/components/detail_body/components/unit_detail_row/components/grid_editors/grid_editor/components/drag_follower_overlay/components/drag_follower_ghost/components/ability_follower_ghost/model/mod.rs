use super::super::super::presentation::FollowerPresentation;
use super::view::AbilityFollowerGhostView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct AbilityFollowerGhostModel {
    pub presentation: FollowerPresentation,
}

impl From<&AbilityFollowerGhostView> for AbilityFollowerGhostModel {
    fn from(view: &AbilityFollowerGhostView) -> Self {
        let AbilityFollowerGhostView { presentation } = view.clone();
        Self { presentation }
    }
}

impl Layer for AbilityFollowerGhostModel {
    type Layer = PresentationLayer;
}

impl Model for AbilityFollowerGhostModel {
    type View = AbilityFollowerGhostView;
}
