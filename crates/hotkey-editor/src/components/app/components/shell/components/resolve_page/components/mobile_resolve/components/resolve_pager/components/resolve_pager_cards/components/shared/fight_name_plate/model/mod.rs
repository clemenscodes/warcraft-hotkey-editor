use super::view::FightNamePlateView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
use warcraft_api::WarcraftObjectId;
#[derive(Props, Clone, PartialEq)]
pub struct FightNamePlateModel {
    #[props(into)]
    pub name: String,
    pub object_id: WarcraftObjectId,
}

impl From<&FightNamePlateView> for FightNamePlateModel {
    fn from(view: &FightNamePlateView) -> Self {
        let FightNamePlateView { name, object_id } = view.clone();
        Self { name, object_id }
    }
}

impl Layer for FightNamePlateModel {
    type Layer = PresentationLayer;
}

impl Model for FightNamePlateModel {
    type View = FightNamePlateView;
}
