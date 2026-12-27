use super::view::SpillSectionTabView;
use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct SpillSectionTabModel {
    #[props(into)]
    pub label: String,
    pub count: usize,
    pub active: bool,
    pub onclick: EventHandler<MouseEvent>,
}

impl From<&SpillSectionTabView> for SpillSectionTabModel {
    fn from(view: &SpillSectionTabView) -> Self {
        let SpillSectionTabView {
            label,
            count,
            active,
            onclick,
        } = view.clone();
        Self {
            label,
            count,
            active,
            onclick,
        }
    }
}

impl Layer for SpillSectionTabModel {
    type Layer = PresentationLayer;
}

impl Model for SpillSectionTabModel {
    type View = SpillSectionTabView;
}
