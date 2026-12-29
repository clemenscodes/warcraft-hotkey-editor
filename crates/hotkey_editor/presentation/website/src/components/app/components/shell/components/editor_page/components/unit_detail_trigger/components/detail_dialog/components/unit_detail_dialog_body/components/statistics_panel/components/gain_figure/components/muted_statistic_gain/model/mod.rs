use super::view::MutedStatisticGainView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct MutedStatisticGainModel {
    pub text: String,
}

impl From<&MutedStatisticGainView> for MutedStatisticGainModel {
    fn from(view: &MutedStatisticGainView) -> Self {
        let MutedStatisticGainView { text } = view.clone();
        Self { text }
    }
}

impl Layer for MutedStatisticGainModel {
    type Layer = PresentationLayer;
}

impl Model for MutedStatisticGainModel {
    type View = MutedStatisticGainView;
}
