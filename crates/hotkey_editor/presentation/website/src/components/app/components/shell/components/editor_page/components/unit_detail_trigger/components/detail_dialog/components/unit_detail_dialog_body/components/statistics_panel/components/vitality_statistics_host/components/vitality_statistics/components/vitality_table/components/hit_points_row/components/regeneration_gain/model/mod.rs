use super::view::RegenerationGainView;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_statistics::HitPointRegeneration;

#[derive(Clone, PartialEq)]
pub struct RegenerationGainModel {
    pub value: HitPointRegeneration,
}

impl From<&RegenerationGainView> for RegenerationGainModel {
    fn from(view: &RegenerationGainView) -> Self {
        let RegenerationGainView { value } = view.clone();
        Self { value }
    }
}

impl Layer for RegenerationGainModel {
    type Layer = PresentationLayer;
}

impl Model for RegenerationGainModel {
    type View = RegenerationGainView;
}
