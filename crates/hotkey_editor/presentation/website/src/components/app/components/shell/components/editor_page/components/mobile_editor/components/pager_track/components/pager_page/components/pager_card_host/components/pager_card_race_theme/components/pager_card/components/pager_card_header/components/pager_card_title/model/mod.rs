use super::view::PagerCardTitleView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::identity::ObjectIdentity;

#[derive(Clone, PartialEq)]
pub struct PagerCardTitleModel {
    pub name: String,
    pub unit_identity: ObjectIdentity,
}

impl From<&PagerCardTitleView> for PagerCardTitleModel {
    fn from(view: &PagerCardTitleView) -> Self {
        let PagerCardTitleView {
            name,
            unit_identity,
        } = view.clone();
        Self {
            name,
            unit_identity,
        }
    }
}

impl Layer for PagerCardTitleModel {
    type Layer = PresentationLayer;
}

impl Model for PagerCardTitleModel {
    type View = PagerCardTitleView;
}
