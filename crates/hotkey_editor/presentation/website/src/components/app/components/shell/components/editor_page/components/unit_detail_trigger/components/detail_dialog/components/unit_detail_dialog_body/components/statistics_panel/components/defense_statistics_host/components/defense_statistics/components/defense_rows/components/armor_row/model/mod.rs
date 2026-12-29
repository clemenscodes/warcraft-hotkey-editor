use super::view::ArmorRowView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::statistics::ArmorFigure as Armor;

#[derive(Clone, PartialEq)]
pub struct ArmorRowModel {
    pub value: Armor,
}

impl From<&ArmorRowView> for ArmorRowModel {
    fn from(view: &ArmorRowView) -> Self {
        let ArmorRowView { value } = view.clone();
        Self { value }
    }
}

impl Layer for ArmorRowModel {
    type Layer = PresentationLayer;
}

impl Model for ArmorRowModel {
    type View = ArmorRowView;
}
