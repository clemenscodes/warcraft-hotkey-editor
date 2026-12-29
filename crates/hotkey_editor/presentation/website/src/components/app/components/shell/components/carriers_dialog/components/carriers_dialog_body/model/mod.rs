use super::view::CarriersDialogBodyView;
use crate::services::carriers::CarrierUnitView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct CarriersDialogBodyModel {
    pub carriers: Vec<CarrierUnitView>,
}

impl From<&CarriersDialogBodyView> for CarriersDialogBodyModel {
    fn from(view: &CarriersDialogBodyView) -> Self {
        let CarriersDialogBodyView { carriers } = view.clone();
        Self { carriers }
    }
}

impl Layer for CarriersDialogBodyModel {
    type Layer = PresentationLayer;
}

impl Model for CarriersDialogBodyModel {
    type View = CarriersDialogBodyView;
}
