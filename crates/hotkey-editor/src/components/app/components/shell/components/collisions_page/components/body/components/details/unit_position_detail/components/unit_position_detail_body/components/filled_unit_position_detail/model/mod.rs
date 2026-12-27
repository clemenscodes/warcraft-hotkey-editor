use super::view::FilledUnitPositionDetailView;
use crate::components::app::components::shell::components::collisions_page::presentation::UnitPositionUnitView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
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
