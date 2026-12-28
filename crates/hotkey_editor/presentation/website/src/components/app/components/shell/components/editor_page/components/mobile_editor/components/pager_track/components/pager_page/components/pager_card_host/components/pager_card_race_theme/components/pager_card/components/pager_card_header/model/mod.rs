use super::view::PagerCardHeaderView;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_identity::ObjectIdentity;

#[derive(Clone, PartialEq)]
pub struct PagerCardHeaderModel {
    pub icon_address: Option<String>,
    pub name: String,
    pub unit_identity: ObjectIdentity,
}

impl From<&PagerCardHeaderView> for PagerCardHeaderModel {
    fn from(view: &PagerCardHeaderView) -> Self {
        let PagerCardHeaderView {
            icon_address,
            name,
            unit_identity,
        } = view.clone();
        Self {
            icon_address,
            name,
            unit_identity,
        }
    }
}

impl Layer for PagerCardHeaderModel {
    type Layer = PresentationLayer;
}

impl Model for PagerCardHeaderModel {
    type View = PagerCardHeaderView;
}
