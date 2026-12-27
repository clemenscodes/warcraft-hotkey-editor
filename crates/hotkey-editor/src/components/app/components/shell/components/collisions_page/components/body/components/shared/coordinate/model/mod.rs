use super::view::CoordinateView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
use warcraft_keybinds::GridCoordinate;

#[derive(Props, Clone, PartialEq)]
pub struct CoordinateModel {
    pub coordinate: GridCoordinate,
}

impl From<&CoordinateView> for CoordinateModel {
    fn from(view: &CoordinateView) -> Self {
        let CoordinateView { coordinate } = view.clone();
        Self { coordinate }
    }
}

impl Layer for CoordinateModel {
    type Layer = PresentationLayer;
}

impl Model for CoordinateModel {
    type View = CoordinateView;
}
