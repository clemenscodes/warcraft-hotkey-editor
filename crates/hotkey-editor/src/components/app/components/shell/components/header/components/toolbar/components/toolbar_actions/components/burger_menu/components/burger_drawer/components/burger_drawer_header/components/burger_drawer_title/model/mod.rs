use super::view::BurgerDrawerTitleView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;

#[derive(Props, Clone, PartialEq)]
pub struct BurgerDrawerTitleModel {
    pub title: &'static str,
}

impl From<&BurgerDrawerTitleView> for BurgerDrawerTitleModel {
    fn from(view: &BurgerDrawerTitleView) -> Self {
        let BurgerDrawerTitleView { title } = view.clone();
        Self { title }
    }
}

impl Layer for BurgerDrawerTitleModel {
    type Layer = PresentationLayer;
}

impl Model for BurgerDrawerTitleModel {
    type View = BurgerDrawerTitleView;
}
