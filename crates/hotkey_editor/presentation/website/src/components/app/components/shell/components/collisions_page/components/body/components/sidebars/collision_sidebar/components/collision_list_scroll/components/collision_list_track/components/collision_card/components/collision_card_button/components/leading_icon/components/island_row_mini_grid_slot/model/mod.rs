use super::view::IslandRowMiniGridSlotView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::coordinate::Coordinate;

#[derive(Clone, PartialEq)]
pub struct IslandRowMiniGridSlotModel {
    pub coordinate: Coordinate,
}

impl From<&IslandRowMiniGridSlotView> for IslandRowMiniGridSlotModel {
    fn from(view: &IslandRowMiniGridSlotView) -> Self {
        let IslandRowMiniGridSlotView { coordinate } = view.clone();
        Self { coordinate }
    }
}

impl Layer for IslandRowMiniGridSlotModel {
    type Layer = PresentationLayer;
}

impl Model for IslandRowMiniGridSlotModel {
    type View = IslandRowMiniGridSlotView;
}
