use super::view::TopConflictPositionView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_grid::Coordinate;

#[derive(Props, Clone, PartialEq)]
pub struct TopConflictPositionModel {
    pub coordinate: Coordinate,
}

impl From<&TopConflictPositionView> for TopConflictPositionModel {
    fn from(view: &TopConflictPositionView) -> Self {
        let TopConflictPositionView { coordinate } = view.clone();
        Self { coordinate }
    }
}

impl Layer for TopConflictPositionModel {
    type Layer = PresentationLayer;
}

impl Model for TopConflictPositionModel {
    type View = TopConflictPositionView;
}
