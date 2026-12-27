use super::view::FightIconView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
#[derive(Props, Clone, PartialEq)]
pub struct FightIconModel {
    pub src: Option<String>,
    #[props(into)]
    pub alt: String,
}

impl From<&FightIconView> for FightIconModel {
    fn from(view: &FightIconView) -> Self {
        let FightIconView { src, alt } = view.clone();
        Self { src, alt }
    }
}

impl Layer for FightIconModel {
    type Layer = PresentationLayer;
}

impl Model for FightIconModel {
    type View = FightIconView;
}
