use super::view::ManaValueView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::statistics::Mana;

#[derive(Clone, PartialEq)]
pub struct ManaValueModel {
    pub value: Mana,
}

impl From<&ManaValueView> for ManaValueModel {
    fn from(view: &ManaValueView) -> Self {
        let ManaValueView { value } = view.clone();
        Self { value }
    }
}

impl Layer for ManaValueModel {
    type Layer = PresentationLayer;
}

impl Model for ManaValueModel {
    type View = ManaValueView;
}
