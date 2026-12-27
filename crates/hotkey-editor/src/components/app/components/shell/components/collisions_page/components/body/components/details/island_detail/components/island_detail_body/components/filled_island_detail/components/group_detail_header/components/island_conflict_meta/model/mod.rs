use super::view::IslandConflictMetaView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_grid::Coordinate;

#[derive(Props, Clone, PartialEq)]
pub struct IslandConflictMetaModel {
    pub coordinate: Coordinate,
    pub count: usize,
}

impl From<&IslandConflictMetaView> for IslandConflictMetaModel {
    fn from(view: &IslandConflictMetaView) -> Self {
        let IslandConflictMetaView { coordinate, count } = view.clone();
        Self { coordinate, count }
    }
}

impl Layer for IslandConflictMetaModel {
    type Layer = PresentationLayer;
}

impl Model for IslandConflictMetaModel {
    type View = IslandConflictMetaView;
}
