use super::view::UnitCategorySectionView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::unit::listing::UnitGroup;

#[derive(Clone, PartialEq)]
pub struct UnitCategorySectionModel {
    pub group: UnitGroup,
}

impl From<&UnitCategorySectionView> for UnitCategorySectionModel {
    fn from(view: &UnitCategorySectionView) -> Self {
        let UnitCategorySectionView { group } = view.clone();
        Self { group }
    }
}

impl Layer for UnitCategorySectionModel {
    type Layer = PresentationLayer;
}

impl Model for UnitCategorySectionModel {
    type View = UnitCategorySectionView;
}
