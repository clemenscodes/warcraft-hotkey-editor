use super::view::PagerCardTitleView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_identity::ObjectIdentity;

#[derive(Props, Clone, PartialEq)]
pub struct PagerCardTitleModel {
    #[props(into)]
    pub name: String,
    pub unit_id: ObjectIdentity,
}

impl From<&PagerCardTitleView> for PagerCardTitleModel {
    fn from(view: &PagerCardTitleView) -> Self {
        let PagerCardTitleView { name, unit_id } = view.clone();
        Self { name, unit_id }
    }
}

impl Layer for PagerCardTitleModel {
    type Layer = PresentationLayer;
}

impl Model for PagerCardTitleModel {
    type View = PagerCardTitleView;
}
