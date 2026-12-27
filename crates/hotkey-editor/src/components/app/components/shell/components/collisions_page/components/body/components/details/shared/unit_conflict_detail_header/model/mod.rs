use super::view::UnitConflictDetailHeaderView;
use crate::components::app::components::shell::components::collisions_page::presentation::UnitIconView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct UnitConflictDetailHeaderModel {
    pub unit: UnitIconView,
    pub count: usize,
}

impl From<&UnitConflictDetailHeaderView> for UnitConflictDetailHeaderModel {
    fn from(view: &UnitConflictDetailHeaderView) -> Self {
        let UnitConflictDetailHeaderView { unit, count } = view.clone();
        Self { unit, count }
    }
}

impl Layer for UnitConflictDetailHeaderModel {
    type Layer = PresentationLayer;
}

impl Model for UnitConflictDetailHeaderModel {
    type View = UnitConflictDetailHeaderView;
}
