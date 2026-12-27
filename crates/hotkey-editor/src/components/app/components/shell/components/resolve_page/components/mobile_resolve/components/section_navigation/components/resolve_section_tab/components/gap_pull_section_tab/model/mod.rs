use super::view::GapPullSectionTabView;
use dioxus::prelude::{EventHandler, MouseEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct GapPullSectionTabModel {
    #[props(into)]
    pub label: String,
    pub count: usize,
    pub active: bool,
    pub onclick: EventHandler<MouseEvent>,
}

impl From<&GapPullSectionTabView> for GapPullSectionTabModel {
    fn from(view: &GapPullSectionTabView) -> Self {
        let GapPullSectionTabView {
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

impl Layer for GapPullSectionTabModel {
    type Layer = PresentationLayer;
}

impl Model for GapPullSectionTabModel {
    type View = GapPullSectionTabView;
}
