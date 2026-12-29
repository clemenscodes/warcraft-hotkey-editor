use super::model::CategoryChevronModel;
use crate::components::app::components::shell::components::icons::{
    ICON_CHEVRON_DOWN, ICON_CHEVRON_RIGHT,
};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::presentation::Presentation;

pub(super) struct CategoryChevronPresentation {
    pub(super) icon: &'static str,
}

impl From<&CategoryChevronModel> for CategoryChevronPresentation {
    fn from(props: &CategoryChevronModel) -> Self {
        let icon = match props.collapse_state {
            true => ICON_CHEVRON_RIGHT,
            false => ICON_CHEVRON_DOWN,
        };
        Self { icon }
    }
}

impl Layer for CategoryChevronPresentation {
    type Layer = PresentationLayer;
}

impl Presentation for CategoryChevronPresentation {
    type Model = CategoryChevronModel;
}
