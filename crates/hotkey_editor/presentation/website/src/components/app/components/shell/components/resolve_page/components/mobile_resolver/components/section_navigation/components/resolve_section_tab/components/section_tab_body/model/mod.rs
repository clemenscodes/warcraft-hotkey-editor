use super::view::SectionTabBodyView;
use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct SectionTabBodyModel {
    pub label: String,
    pub count: usize,
    pub activity: bool,
    pub click_handler: EventHandler<MouseEvent>,
}

impl From<&SectionTabBodyView> for SectionTabBodyModel {
    fn from(view: &SectionTabBodyView) -> Self {
        let SectionTabBodyView {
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

impl Layer for SectionTabBodyModel {
    type Layer = PresentationLayer;
}

impl Model for SectionTabBodyModel {
    type View = SectionTabBodyView;
}
