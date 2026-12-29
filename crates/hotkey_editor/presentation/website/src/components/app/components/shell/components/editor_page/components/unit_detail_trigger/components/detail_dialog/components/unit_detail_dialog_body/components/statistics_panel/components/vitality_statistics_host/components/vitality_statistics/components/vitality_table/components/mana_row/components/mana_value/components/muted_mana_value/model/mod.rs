use super::view::MutedManaValueView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct MutedManaValueModel {
    pub text: String,
}

impl From<&MutedManaValueView> for MutedManaValueModel {
    fn from(view: &MutedManaValueView) -> Self {
        let MutedManaValueView { text } = view.clone();
        Self { text }
    }
}

impl Layer for MutedManaValueModel {
    type Layer = PresentationLayer;
}

impl Model for MutedManaValueModel {
    type View = MutedManaValueView;
}
