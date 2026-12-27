use super::view::IslandDetailHeaderView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
use warcraft_keybinds::GridCoordinate;

#[derive(Props, Clone, PartialEq)]
pub struct IslandDetailHeaderModel {
    pub coordinate: GridCoordinate,
    pub count: usize,
}

impl From<&IslandDetailHeaderView> for IslandDetailHeaderModel {
    fn from(view: &IslandDetailHeaderView) -> Self {
        let IslandDetailHeaderView { coordinate, count } = view.clone();
        Self { coordinate, count }
    }
}

impl Layer for IslandDetailHeaderModel {
    type Layer = PresentationLayer;
}

impl Model for IslandDetailHeaderModel {
    type View = IslandDetailHeaderView;
}
