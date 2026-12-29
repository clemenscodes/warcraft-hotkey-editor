use super::view::ActiveHitPointsRegenerationGainView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct ActiveHitPointsRegenerationGainModel {
    pub text: String,
    pub mark: Option<&'static str>,
    pub condition: Option<&'static str>,
}

impl From<&ActiveHitPointsRegenerationGainView> for ActiveHitPointsRegenerationGainModel {
    fn from(view: &ActiveHitPointsRegenerationGainView) -> Self {
        let ActiveHitPointsRegenerationGainView {
            text,
            mark,
            condition,
        } = view.clone();
        Self {
            text,
            mark,
            condition,
        }
    }
}

impl Layer for ActiveHitPointsRegenerationGainModel {
    type Layer = PresentationLayer;
}

impl Model for ActiveHitPointsRegenerationGainModel {
    type View = ActiveHitPointsRegenerationGainView;
}
