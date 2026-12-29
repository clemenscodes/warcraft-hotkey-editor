use super::view::CategoryScrollView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::unit::listing::UnitGroup;

#[derive(Clone, PartialEq)]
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
