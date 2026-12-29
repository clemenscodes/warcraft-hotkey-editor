use super::view::CarrierCardView;
use crate::services::carriers::CarrierUnitView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct CarrierCardModel {
    pub carrier: CarrierUnitView,
}

impl From<&CarrierCardView> for CarrierCardModel {
    fn from(view: &CarrierCardView) -> Self {
        let CarrierCardView { carrier } = view.clone();
        Self { carrier }
    }
}

impl Layer for CarrierCardModel {
    type Layer = PresentationLayer;
}

impl Model for CarrierCardModel {
    type View = CarrierCardView;
}
