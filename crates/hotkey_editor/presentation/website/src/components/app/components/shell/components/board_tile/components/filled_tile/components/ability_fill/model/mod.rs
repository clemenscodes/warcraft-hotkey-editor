use super::view::AbilityFillView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct AbilityFillModel {
    pub activity: bool,
}

impl From<&AbilityFillView> for AbilityFillModel {
    fn from(view: &AbilityFillView) -> Self {
        let AbilityFillView { activity } = view.clone();
        Self { activity }
    }
}

impl Layer for AbilityFillModel {
    type Layer = PresentationLayer;
}

impl Model for AbilityFillModel {
    type View = AbilityFillView;
}
