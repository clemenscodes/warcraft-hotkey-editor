use super::view::PagerCardView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_api::WarcraftObjectId;

#[derive(Props, Clone, PartialEq)]
pub struct PagerCardModel {
    pub unit_id: WarcraftObjectId,
}

impl From<&PagerCardView> for PagerCardModel {
    fn from(view: &PagerCardView) -> Self {
        let PagerCardView { unit_id } = view.clone();
        Self { unit_id }
    }
}

impl Layer for PagerCardModel {
    type Layer = PresentationLayer;
}

impl Model for PagerCardModel {
    type View = PagerCardView;
}
