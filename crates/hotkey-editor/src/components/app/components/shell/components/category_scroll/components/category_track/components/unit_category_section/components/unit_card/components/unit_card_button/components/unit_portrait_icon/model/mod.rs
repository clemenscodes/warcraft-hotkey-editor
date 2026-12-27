use super::view::UnitPortraitIconView;
use crate::components::app::components::shell::components::icons::IconUrl;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct UnitPortraitIconModel {
    pub icon_path: Option<IconUrl>,
    #[props(into)]
    pub display_name: String,
}

impl From<&UnitPortraitIconView> for UnitPortraitIconModel {
    fn from(view: &UnitPortraitIconView) -> Self {
        let UnitPortraitIconView {
            icon_path,
            display_name,
        } = view.clone();
        Self {
            icon_path,
            display_name,
        }
    }
}

impl Layer for UnitPortraitIconModel {
    type Layer = PresentationLayer;
}

impl Model for UnitPortraitIconModel {
    type View = UnitPortraitIconView;
}
