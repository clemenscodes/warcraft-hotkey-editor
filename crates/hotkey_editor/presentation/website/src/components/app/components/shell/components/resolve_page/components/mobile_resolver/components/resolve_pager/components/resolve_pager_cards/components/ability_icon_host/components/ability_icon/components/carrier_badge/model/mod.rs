use super::view::CarrierBadgeView;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Clone, PartialEq)]
pub struct CarrierBadgeModel {
    pub count: usize,
    pub winner_state: bool,
}

impl From<&CarrierBadgeView> for CarrierBadgeModel {
    fn from(view: &CarrierBadgeView) -> Self {
        let CarrierBadgeView {
            count,
            winner_state,
        } = view.clone();
        Self {
            count,
            winner_state,
        }
    }
}

impl Layer for CarrierBadgeModel {
    type Layer = PresentationLayer;
}

impl Model for CarrierBadgeModel {
    type View = CarrierBadgeView;
}
