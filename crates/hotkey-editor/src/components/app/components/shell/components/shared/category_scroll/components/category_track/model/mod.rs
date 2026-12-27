use super::view::CategoryTrackView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
use warcraft_api::UnitCatalogGroup;

#[derive(Props, Clone, PartialEq)]
pub struct CategoryTrackModel {
    pub groups: Vec<UnitCatalogGroup>,
}

impl From<&CategoryTrackView> for CategoryTrackModel {
    fn from(view: &CategoryTrackView) -> Self {
        let CategoryTrackView { groups } = view.clone();
        Self { groups }
    }
}

impl Layer for CategoryTrackModel {
    type Layer = PresentationLayer;
}

impl Model for CategoryTrackModel {
    type View = CategoryTrackView;
}
