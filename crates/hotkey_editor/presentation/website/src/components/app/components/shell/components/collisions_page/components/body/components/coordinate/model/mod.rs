use super::view::CoordinateView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::coordinate::Coordinate;

#[derive(Clone, PartialEq)]
pub struct CoordinateModel {
    pub coordinate: Coordinate,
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
