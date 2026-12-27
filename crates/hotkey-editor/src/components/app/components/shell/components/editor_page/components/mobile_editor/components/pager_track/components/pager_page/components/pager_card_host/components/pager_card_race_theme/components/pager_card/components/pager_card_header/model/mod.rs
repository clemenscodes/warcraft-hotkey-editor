use super::view::PagerCardHeaderView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_identity::ObjectIdentity;

#[derive(Props, Clone, PartialEq)]
pub struct PagerCardHeaderModel {
    pub icon_url: Option<String>,
    #[props(into)]
    pub name: String,
    pub unit_id: ObjectIdentity,
}

impl From<&PagerCardHeaderView> for PagerCardHeaderModel {
    fn from(view: &PagerCardHeaderView) -> Self {
        let PagerCardHeaderView {
            icon_url,
            name,
            unit_id,
        } = view.clone();
        Self {
            icon_url,
            name,
            unit_id,
        }
    }
}

impl Layer for PagerCardHeaderModel {
    type Layer = PresentationLayer;
}

impl Model for PagerCardHeaderModel {
    type View = PagerCardHeaderView;
}
