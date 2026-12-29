use super::view::PagerCardView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::identity::ObjectIdentity;

#[derive(Clone, PartialEq)]
pub struct PagerCardModel {
    pub unit_identity: ObjectIdentity,
}

impl From<&PagerCardView> for PagerCardModel {
    fn from(view: &PagerCardView) -> Self {
        let PagerCardView { unit_identity } = view.clone();
        Self { unit_identity }
    }
}

impl Layer for PagerCardModel {
    type Layer = PresentationLayer;
}

impl Model for PagerCardModel {
    type View = PagerCardView;
}
