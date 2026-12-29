use super::view::FilledUnitPositionDetailView;
use crate::components::app::components::shell::components::collisions_page::presentation::UnitPositionUnitView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct FilledUnitPositionDetailModel {
    pub unit_view: UnitPositionUnitView,
}

impl From<&FilledUnitPositionDetailView> for FilledUnitPositionDetailModel {
    fn from(view: &FilledUnitPositionDetailView) -> Self {
        let FilledUnitPositionDetailView { unit_view } = view.clone();
        Self { unit_view }
    }
}

impl Layer for FilledUnitPositionDetailModel {
    type Layer = PresentationLayer;
}

impl Model for FilledUnitPositionDetailModel {
    type View = FilledUnitPositionDetailView;
}
