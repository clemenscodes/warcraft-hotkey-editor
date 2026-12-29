use super::view::GapPullSectionTabView;
use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct GapPullSectionTabModel {
    pub label: String,
    pub count: usize,
    pub activity: bool,
    pub click_handler: EventHandler<MouseEvent>,
}

impl From<&GapPullSectionTabView> for GapPullSectionTabModel {
    fn from(view: &GapPullSectionTabView) -> Self {
        let GapPullSectionTabView {
            label,
            count,
            activity,
            click_handler,
        } = view.clone();
        Self {
            label,
            count,
            activity,
            click_handler,
        }
    }
}

impl Layer for GapPullSectionTabModel {
    type Layer = PresentationLayer;
}

impl Model for GapPullSectionTabModel {
    type View = GapPullSectionTabView;
}
