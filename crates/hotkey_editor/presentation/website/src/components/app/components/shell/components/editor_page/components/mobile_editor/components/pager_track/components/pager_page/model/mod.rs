use super::view::PagerPageView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::identity::ObjectIdentity;

#[derive(Clone, PartialEq)]
pub struct PagerPageModel {
    pub unit_identities: Vec<ObjectIdentity>,
}

impl From<&PagerPageView> for PagerPageModel {
    fn from(view: &PagerPageView) -> Self {
        let PagerPageView { unit_identities } = view.clone();
        Self { unit_identities }
    }
}

impl Layer for PagerPageModel {
    type Layer = PresentationLayer;
}

impl Model for PagerPageModel {
    type View = PagerPageView;
}
