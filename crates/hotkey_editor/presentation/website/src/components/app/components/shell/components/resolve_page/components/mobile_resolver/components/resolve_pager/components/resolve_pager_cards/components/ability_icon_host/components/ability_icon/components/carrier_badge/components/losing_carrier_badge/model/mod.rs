use super::view::LosingCarrierBadgeView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct LosingCarrierBadgeModel {
    pub count: usize,
}

impl From<&LosingCarrierBadgeView> for LosingCarrierBadgeModel {
    fn from(view: &LosingCarrierBadgeView) -> Self {
        let LosingCarrierBadgeView { count } = view.clone();
        Self { count }
    }
}

impl Layer for LosingCarrierBadgeModel {
    type Layer = PresentationLayer;
}

impl Model for LosingCarrierBadgeModel {
    type View = LosingCarrierBadgeView;
}
