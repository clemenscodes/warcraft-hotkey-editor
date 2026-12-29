use super::view::UnitPositionPagerCardHostView;
use crate::components::app::components::shell::components::collisions_page::presentation::UnitPositionUnitView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct UnitPositionPagerCardHostModel {
    pub unit: UnitPositionUnitView,
}

impl From<&UnitPositionPagerCardHostView> for UnitPositionPagerCardHostModel {
    fn from(view: &UnitPositionPagerCardHostView) -> Self {
        let UnitPositionPagerCardHostView { unit } = view.clone();
        Self { unit }
    }
}

impl Layer for UnitPositionPagerCardHostModel {
    type Layer = PresentationLayer;
}

impl Model for UnitPositionPagerCardHostModel {
    type View = UnitPositionPagerCardHostView;
}
