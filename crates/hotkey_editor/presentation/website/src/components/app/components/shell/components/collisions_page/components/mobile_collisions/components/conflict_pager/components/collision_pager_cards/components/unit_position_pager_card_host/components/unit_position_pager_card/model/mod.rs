use super::view::UnitPositionPagerCardView;
use crate::components::app::components::shell::components::collisions_page::presentation::UnitPositionUnitView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct UnitPositionPagerCardModel {
    pub unit: UnitPositionUnitView,
}

impl From<&UnitPositionPagerCardView> for UnitPositionPagerCardModel {
    fn from(view: &UnitPositionPagerCardView) -> Self {
        let UnitPositionPagerCardView { unit } = view.clone();
        Self { unit }
    }
}

impl Layer for UnitPositionPagerCardModel {
    type Layer = PresentationLayer;
}

impl Model for UnitPositionPagerCardModel {
    type View = UnitPositionPagerCardView;
}
