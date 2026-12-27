use super::view::MenuListView;
use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct MenuListModel {
    #[props(into)]
    pub unit_label: String,
    #[props(into)]
    pub ability_label: String,
    pub unit_is_active: bool,
    pub ability_is_active: bool,
    pub select_unit: EventHandler<MouseEvent>,
    pub select_ability: EventHandler<MouseEvent>,
}

impl From<&MenuListView> for MenuListModel {
    fn from(view: &MenuListView) -> Self {
        let MenuListView {
            unit_label,
            ability_label,
            unit_is_active,
            ability_is_active,
            select_unit,
            select_ability,
        } = view.clone();
        Self {
            unit_label,
            ability_label,
            unit_is_active,
            ability_is_active,
            select_unit,
            select_ability,
        }
    }
}

impl Layer for MenuListModel {
    type Layer = PresentationLayer;
}

impl Model for MenuListModel {
    type View = MenuListView;
}
