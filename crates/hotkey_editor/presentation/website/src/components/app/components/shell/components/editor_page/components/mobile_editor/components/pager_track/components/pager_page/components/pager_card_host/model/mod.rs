use super::view::PagerCardHostView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::identity::ObjectIdentity;

#[derive(Clone, PartialEq)]
pub struct PagerCardHostModel {
    pub unit_identity: ObjectIdentity,
}

impl From<&PagerCardHostView> for PagerCardHostModel {
    fn from(view: &PagerCardHostView) -> Self {
        let PagerCardHostView { unit_identity } = view.clone();
        Self { unit_identity }
    }
}

impl Layer for PagerCardHostModel {
    type Layer = PresentationLayer;
}

impl Model for PagerCardHostModel {
    type View = PagerCardHostView;
}
