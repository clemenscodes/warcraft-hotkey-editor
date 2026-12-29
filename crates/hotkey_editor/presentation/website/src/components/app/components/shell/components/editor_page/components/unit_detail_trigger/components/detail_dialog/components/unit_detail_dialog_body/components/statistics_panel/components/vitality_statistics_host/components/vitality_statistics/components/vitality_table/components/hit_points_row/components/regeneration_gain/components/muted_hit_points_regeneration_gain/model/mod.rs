use super::view::MutedHitPointsRegenerationGainView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct MutedHitPointsRegenerationGainModel {
    pub text: String,
    pub mark: Option<&'static str>,
    pub condition: Option<&'static str>,
}

impl From<&MutedHitPointsRegenerationGainView> for MutedHitPointsRegenerationGainModel {
    fn from(view: &MutedHitPointsRegenerationGainView) -> Self {
        let MutedHitPointsRegenerationGainView {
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

impl Layer for MutedHitPointsRegenerationGainModel {
    type Layer = PresentationLayer;
}

impl Model for MutedHitPointsRegenerationGainModel {
    type View = MutedHitPointsRegenerationGainView;
}
