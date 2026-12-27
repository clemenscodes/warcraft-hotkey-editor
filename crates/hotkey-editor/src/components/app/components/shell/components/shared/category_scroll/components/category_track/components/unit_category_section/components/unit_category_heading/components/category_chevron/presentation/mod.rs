use super::model::CategoryChevronModel;
use crate::components::app::components::shell::components::shared::icons::{
    ICON_CHEVRON_DOWN, ICON_CHEVRON_RIGHT,
};
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::presentation::Presentation;

pub(super) struct CategoryChevronPresentation {
    pub(super) icon: &'static str,
}

impl From<&CategoryChevronModel> for CategoryChevronPresentation {
    fn from(props: &CategoryChevronModel) -> Self {
        let icon = match props.is_collapsed {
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
