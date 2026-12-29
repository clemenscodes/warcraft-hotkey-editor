use super::view::MiniGridSlotView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::coordinate::Coordinate;

#[derive(Clone, PartialEq)]
pub struct MiniGridSlotModel {
    pub coordinate: Coordinate,
}

impl From<&MiniGridSlotView> for MiniGridSlotModel {
    fn from(view: &MiniGridSlotView) -> Self {
        let MiniGridSlotView { coordinate } = view.clone();
        Self { coordinate }
    }
}

impl Layer for MiniGridSlotModel {
    type Layer = PresentationLayer;
}

impl Model for MiniGridSlotModel {
    type View = MiniGridSlotView;
}
