use super::model::UnitCardIconModel;
use crate::components::app::components::shell::components::shared::framed_icon::IconRadius;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::presentation::Presentation;

pub struct UnitCardIconPresentation {
    pub(super) src: Option<String>,
    pub(super) alt: String,
    pub(super) radius: IconRadius,
    pub(super) hover_glow: bool,
    pub(super) placeholder: bool,
}

impl From<&UnitCardIconModel> for UnitCardIconPresentation {
    fn from(model: &UnitCardIconModel) -> Self {
        let UnitCardIconModel {
            icon_path,
            display_name,
        } = model.clone();
        let src = icon_path.map(|icon_url| icon_url.to_string());
        let radius = IconRadius::Hairline;
        let hover_glow = false;
        let placeholder = true;
        Self {
            src,
            alt: display_name,
            radius,
            hover_glow,
            placeholder,
        }
    }
}

impl Layer for UnitCardIconPresentation {
    type Layer = PresentationLayer;
}

impl Presentation for UnitCardIconPresentation {
    type Model = UnitCardIconModel;
}
