use super::view::SectionTabBodyView;
use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct SectionTabBodyModel {
    #[props(into)]
    pub label: String,
    pub count: usize,
    pub active: bool,
    pub onclick: EventHandler<MouseEvent>,
}

impl From<&SectionTabBodyView> for SectionTabBodyModel {
    fn from(view: &SectionTabBodyView) -> Self {
        let SectionTabBodyView {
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

impl Layer for SectionTabBodyModel {
    type Layer = PresentationLayer;
}

impl Model for SectionTabBodyModel {
    type View = SectionTabBodyView;
}
