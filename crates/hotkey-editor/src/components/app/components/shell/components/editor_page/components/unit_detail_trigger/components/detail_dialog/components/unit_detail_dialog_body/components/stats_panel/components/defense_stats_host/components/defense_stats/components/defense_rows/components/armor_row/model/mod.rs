use super::view::ArmorRowView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_statistics::ArmorFigure as Armor;

#[derive(Props, Clone, PartialEq)]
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
