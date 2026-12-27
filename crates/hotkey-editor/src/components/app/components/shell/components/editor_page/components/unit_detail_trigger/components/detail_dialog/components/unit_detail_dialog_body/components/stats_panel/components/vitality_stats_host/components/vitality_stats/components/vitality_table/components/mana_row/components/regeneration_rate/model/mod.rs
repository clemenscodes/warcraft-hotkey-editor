use super::view::RegenerationRateView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_statistics::ManaRegeneration;

#[derive(Props, Clone, PartialEq)]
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
