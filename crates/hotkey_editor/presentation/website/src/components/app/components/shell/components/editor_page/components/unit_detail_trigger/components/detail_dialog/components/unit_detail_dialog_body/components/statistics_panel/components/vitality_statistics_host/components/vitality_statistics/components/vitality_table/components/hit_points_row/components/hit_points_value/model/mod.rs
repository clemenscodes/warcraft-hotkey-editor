use super::view::HitPointsValueView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::statistics::HitPoints;

#[derive(Clone, PartialEq)]
pub struct HitPointsValueModel {
    pub value: HitPoints,
}

impl From<&HitPointsValueView> for HitPointsValueModel {
    fn from(view: &HitPointsValueView) -> Self {
        let HitPointsValueView { value } = view.clone();
        Self { value }
    }
}

impl Layer for HitPointsValueModel {
    type Layer = PresentationLayer;
}

impl Model for HitPointsValueModel {
    type View = HitPointsValueView;
}
