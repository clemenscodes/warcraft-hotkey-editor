use super::view::HitPointsRowView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::statistics::HitPoints;
use hotkey_editor_application::statistics::regeneration::HitPointRegeneration;

#[derive(Clone, PartialEq)]
pub struct HitPointsRowModel {
    pub value: HitPoints,
    pub regeneration: HitPointRegeneration,
}

impl From<&HitPointsRowView> for HitPointsRowModel {
    fn from(view: &HitPointsRowView) -> Self {
        let HitPointsRowView {
            value,
            regeneration,
        } = view.clone();
        Self {
            value,
            regeneration,
        }
    }
}

impl Layer for HitPointsRowModel {
    type Layer = PresentationLayer;
}

impl Model for HitPointsRowModel {
    type View = HitPointsRowView;
}
