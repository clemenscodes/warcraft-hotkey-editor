use super::view::UnitPositionDetailBodyView;
use crate::components::app::components::shell::components::collisions_page::presentation::UnitPositionUnitView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct UnitPositionDetailBodyModel {
    pub units: Vec<UnitPositionUnitView>,
}

impl From<&UnitPositionDetailBodyView> for UnitPositionDetailBodyModel {
    fn from(view: &UnitPositionDetailBodyView) -> Self {
        let UnitPositionDetailBodyView { units } = view.clone();
        Self { units }
    }
}

impl Layer for UnitPositionDetailBodyModel {
    type Layer = PresentationLayer;
}

impl Model for UnitPositionDetailBodyModel {
    type View = UnitPositionDetailBodyView;
}
