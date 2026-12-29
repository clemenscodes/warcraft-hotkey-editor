use super::view::WinnerCarrierBadgeView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct WinnerCarrierBadgeModel {
    pub count: usize,
}

impl From<&WinnerCarrierBadgeView> for WinnerCarrierBadgeModel {
    fn from(view: &WinnerCarrierBadgeView) -> Self {
        let WinnerCarrierBadgeView { count } = view.clone();
        Self { count }
    }
}

impl Layer for WinnerCarrierBadgeModel {
    type Layer = PresentationLayer;
}

impl Model for WinnerCarrierBadgeModel {
    type View = WinnerCarrierBadgeView;
}
