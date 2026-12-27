use super::view::CarrierObjectIdView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_api::WarcraftObjectId;
#[derive(Props, Clone, PartialEq)]
pub struct CarrierObjectIdModel {
    pub unit_id: WarcraftObjectId,
}

impl From<&CarrierObjectIdView> for CarrierObjectIdModel {
    fn from(view: &CarrierObjectIdView) -> Self {
        let CarrierObjectIdView { unit_id } = view.clone();
        Self { unit_id }
    }
}

impl Layer for CarrierObjectIdModel {
    type Layer = PresentationLayer;
}

impl Model for CarrierObjectIdModel {
    type View = CarrierObjectIdView;
}
