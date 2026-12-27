use super::view::CarriersDialogView;
use crate::services::carriers::InspectedAbility;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct CarriersDialogModel {
    pub ability: Option<InspectedAbility>,
    pub on_close: Callback<()>,
}

impl From<&CarriersDialogView> for CarriersDialogModel {
    fn from(view: &CarriersDialogView) -> Self {
        let CarriersDialogView { ability, on_close } = view.clone();
        Self { ability, on_close }
    }
}

impl Layer for CarriersDialogModel {
    type Layer = PresentationLayer;
}

impl Model for CarriersDialogModel {
    type View = CarriersDialogView;
}
