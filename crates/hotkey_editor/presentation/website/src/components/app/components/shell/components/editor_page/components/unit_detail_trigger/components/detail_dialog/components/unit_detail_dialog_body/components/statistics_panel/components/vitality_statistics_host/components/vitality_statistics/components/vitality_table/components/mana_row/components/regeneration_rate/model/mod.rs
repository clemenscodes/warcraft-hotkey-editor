use super::view::RegenerationRateView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::statistics::regeneration::ManaRegeneration;

#[derive(Clone, PartialEq)]
pub struct RegenerationRateModel {
    pub value: ManaRegeneration,
}

impl From<&RegenerationRateView> for RegenerationRateModel {
    fn from(view: &RegenerationRateView) -> Self {
        let RegenerationRateView { value } = view.clone();
        Self { value }
    }
}

impl Layer for RegenerationRateModel {
    type Layer = PresentationLayer;
}

impl Model for RegenerationRateModel {
    type View = RegenerationRateView;
}
