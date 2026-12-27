use super::view::MatchupValueView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct MatchupValueModel {
    pub multiplier: f32,
}

impl From<&MatchupValueView> for MatchupValueModel {
    fn from(view: &MatchupValueView) -> Self {
        let MatchupValueView { multiplier } = view.clone();
        Self { multiplier }
    }
}

impl Layer for MatchupValueModel {
    type Layer = PresentationLayer;
}

impl Model for MatchupValueModel {
    type View = MatchupValueView;
}
