use super::view::BurgerDrawerView;
use dioxus::prelude::EventHandler;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct BurgerDrawerModel {
    pub close_handler: EventHandler<()>,
}

impl From<&BurgerDrawerView> for BurgerDrawerModel {
    fn from(view: &BurgerDrawerView) -> Self {
        let BurgerDrawerView { close_handler } = view.clone();
        Self { close_handler }
    }
}

impl Layer for BurgerDrawerModel {
    type Layer = PresentationLayer;
}

impl Model for BurgerDrawerModel {
    type View = BurgerDrawerView;
}
