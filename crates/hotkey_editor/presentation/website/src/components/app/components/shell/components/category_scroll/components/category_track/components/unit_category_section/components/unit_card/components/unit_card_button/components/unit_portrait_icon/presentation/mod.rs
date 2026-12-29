use super::model::UnitPortraitIconModel;
use crate::components::app::components::shell::components::framed_icon::IconRadius;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::presentation::Presentation;

pub struct UnitPortraitIconPresentation {
    pub(super) source: Option<String>,
    pub(super) alternative: String,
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
        let source = icon_path.map(|icon_address| icon_address.to_string());
        let radius = IconRadius::Hairline;
        let hover_glow = false;
        let placeholder = true;
        Self {
            source,
            alternative: display_name,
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
