use super::view::PagerCardTitleView;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_identity::ObjectIdentity;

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
