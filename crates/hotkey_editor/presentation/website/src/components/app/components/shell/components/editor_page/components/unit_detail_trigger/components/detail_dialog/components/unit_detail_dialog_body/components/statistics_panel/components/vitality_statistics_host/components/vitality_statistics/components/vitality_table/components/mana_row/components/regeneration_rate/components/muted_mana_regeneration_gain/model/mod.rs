use super::view::MutedManaRegenerationGainView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct MutedManaRegenerationGainModel {
    pub text: String,
}

impl From<&MutedManaRegenerationGainView> for MutedManaRegenerationGainModel {
    fn from(view: &MutedManaRegenerationGainView) -> Self {
        let MutedManaRegenerationGainView { text } = view.clone();
        Self { text }
    }
}

impl Layer for MutedManaRegenerationGainModel {
    type Layer = PresentationLayer;
}

impl Model for MutedManaRegenerationGainModel {
    type View = MutedManaRegenerationGainView;
}
