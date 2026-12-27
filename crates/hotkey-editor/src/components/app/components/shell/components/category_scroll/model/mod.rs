use super::view::CategoryScrollView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_application::unit::listing::UnitGroup;

#[derive(Props, Clone, PartialEq)]
pub struct CategoryScrollModel {
    pub groups: Vec<UnitGroup>,
}

impl From<&CategoryScrollView> for CategoryScrollModel {
    fn from(view: &CategoryScrollView) -> Self {
        let CategoryScrollView { groups } = view.clone();
        Self { groups }
    }
}

impl Layer for CategoryScrollModel {
    type Layer = PresentationLayer;
}

impl Model for CategoryScrollModel {
    type View = CategoryScrollView;
}
