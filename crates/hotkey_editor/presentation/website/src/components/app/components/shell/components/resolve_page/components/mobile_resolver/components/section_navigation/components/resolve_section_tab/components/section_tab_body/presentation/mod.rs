use super::model::SectionTabBodyModel;
use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::presentation::Presentation;

pub(super) struct SectionTabBodyPresentation {
    pub(super) text: String,
    pub(super) count: usize,
    pub(super) current_value: &'static str,
    pub(super) click_handler: EventHandler<MouseEvent>,
}

impl From<&SectionTabBodyModel> for SectionTabBodyPresentation {
    fn from(props: &SectionTabBodyModel) -> Self {
        let text = props.label.clone();
        let count = props.count;
        let current_value = match props.activity {
            true => "true",
            false => "false",
        };
        let click_handler = props.click_handler;
        Self {
            text,
            count,
            current_value,
            click_handler,
        }
    }
}

impl Layer for SectionTabBodyPresentation {
    type Layer = PresentationLayer;
}

impl Presentation for SectionTabBodyPresentation {
    type Model = SectionTabBodyModel;
}
