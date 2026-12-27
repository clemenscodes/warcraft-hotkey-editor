use super::view::RaceScopeBadgeView;
use dioxus::prelude::{EventHandler, KeyboardEvent, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_race::Race;

#[derive(Props, Clone, PartialEq)]
pub struct RaceScopeBadgeModel {
    pub race: Race,
    pub is_active: bool,
    pub label: String,
    pub onclick: EventHandler<MouseEvent>,
    pub onkeydown: EventHandler<KeyboardEvent>,
}

impl From<&RaceScopeBadgeView> for RaceScopeBadgeModel {
    fn from(view: &RaceScopeBadgeView) -> Self {
        let RaceScopeBadgeView {
            race,
            is_active,
            label,
            onclick,
            onkeydown,
        } = view.clone();
        Self {
            race,
            is_active,
            label,
            onclick,
            onkeydown,
        }
    }
}

impl Layer for RaceScopeBadgeModel {
    type Layer = PresentationLayer;
}

impl Model for RaceScopeBadgeModel {
    type View = RaceScopeBadgeView;
}
