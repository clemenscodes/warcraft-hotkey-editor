use super::view::EffectiveHitPointsRowView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::statistics::EffectiveHitPoints;

#[derive(Clone, PartialEq)]
pub struct EffectiveHitPointsRowModel {
    pub value: EffectiveHitPoints,
}

impl From<&EffectiveHitPointsRowView> for EffectiveHitPointsRowModel {
    fn from(view: &EffectiveHitPointsRowView) -> Self {
        let EffectiveHitPointsRowView { value } = view.clone();
        Self { value }
    }
}

impl Layer for EffectiveHitPointsRowModel {
    type Layer = PresentationLayer;
}

impl Model for EffectiveHitPointsRowModel {
    type View = EffectiveHitPointsRowView;
}
