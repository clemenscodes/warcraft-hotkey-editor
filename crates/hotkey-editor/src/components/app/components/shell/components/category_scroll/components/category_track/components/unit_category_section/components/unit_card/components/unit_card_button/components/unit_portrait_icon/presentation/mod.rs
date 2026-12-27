use super::model::UnitPortraitIconModel;
use crate::components::app::components::shell::components::framed_icon::IconRadius;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::presentation::Presentation;

pub struct UnitPortraitIconPresentation {
    pub(super) src: Option<String>,
    pub(super) alt: String,
    pub(super) radius: IconRadius,
    pub(super) hover_glow: bool,
    pub(super) placeholder: bool,
}

impl From<&UnitPortraitIconModel> for UnitPortraitIconPresentation {
    fn from(model: &UnitPortraitIconModel) -> Self {
        let UnitPortraitIconModel {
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

impl Layer for UnitPortraitIconPresentation {
    type Layer = PresentationLayer;
}

impl Presentation for UnitPortraitIconPresentation {
    type Model = UnitPortraitIconModel;
}
