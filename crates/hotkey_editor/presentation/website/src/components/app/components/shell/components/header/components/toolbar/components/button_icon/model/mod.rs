use super::view::ButtonIconView;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Clone, PartialEq)]
pub struct ButtonIconModel {
    pub icon: &'static str,
}

impl From<&ButtonIconView> for ButtonIconModel {
    fn from(view: &ButtonIconView) -> Self {
        let ButtonIconView { icon } = view.clone();
        Self { icon }
    }
}

impl Layer for ButtonIconModel {
    type Layer = PresentationLayer;
}

impl Model for ButtonIconModel {
    type View = ButtonIconView;
}
