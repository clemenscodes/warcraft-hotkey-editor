use super::view::CategoryTrackView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_application::unit::listing::UnitGroup;

#[derive(Props, Clone, PartialEq)]
pub struct CategoryTrackModel {
    pub groups: Vec<UnitGroup>,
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
