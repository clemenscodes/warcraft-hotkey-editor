use super::view::AbilityIdView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
use warcraft_api::WarcraftObjectId;

#[derive(Props, Clone, PartialEq)]
pub struct AbilityIdModel {
    pub object_id: WarcraftObjectId,
}

impl From<&AbilityIdView> for AbilityIdModel {
    fn from(view: &AbilityIdView) -> Self {
        let AbilityIdView { object_id } = view.clone();
        Self { object_id }
    }
}

impl Layer for AbilityIdModel {
    type Layer = PresentationLayer;
}

impl Model for AbilityIdModel {
    type View = AbilityIdView;
}
