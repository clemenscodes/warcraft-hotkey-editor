use super::view::MiniGridView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::coordinate::Coordinate;

#[derive(Clone, PartialEq)]
pub struct MiniGridModel {
    pub coordinate: Coordinate,
}

impl From<&MiniGridView> for MiniGridModel {
    fn from(view: &MiniGridView) -> Self {
        let MiniGridView { coordinate } = view.clone();
        Self { coordinate }
    }
}

impl Layer for MiniGridModel {
    type Layer = PresentationLayer;
}

impl Model for MiniGridModel {
    type View = MiniGridView;
}
