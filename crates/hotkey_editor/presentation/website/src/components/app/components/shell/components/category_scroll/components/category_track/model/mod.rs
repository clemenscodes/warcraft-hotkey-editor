use super::view::CategoryTrackView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::unit::listing::UnitGroup;

#[derive(Clone, PartialEq)]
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
