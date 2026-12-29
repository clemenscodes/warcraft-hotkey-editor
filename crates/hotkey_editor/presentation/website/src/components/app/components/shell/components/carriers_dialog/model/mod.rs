use super::view::CarriersDialogView;
use crate::services::carriers::InspectedAbility;
use dioxus::prelude::Callback;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct CarriersDialogModel {
    pub ability: Option<InspectedAbility>,
    pub close_handler: Callback<()>,
}

impl From<&CarriersDialogView> for CarriersDialogModel {
    fn from(view: &CarriersDialogView) -> Self {
        let CarriersDialogView {
            ability,
            close_handler,
        } = view.clone();
        Self {
            ability,
            close_handler,
        }
    }
}

impl Layer for CarriersDialogModel {
    type Layer = PresentationLayer;
}

impl Model for CarriersDialogModel {
    type View = CarriersDialogView;
}
