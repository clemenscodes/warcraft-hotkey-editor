use super::view::BurgerDrawerHeaderView;
use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct BurgerDrawerHeaderModel {
    pub click_handler: EventHandler<MouseEvent>,
}

impl From<&BurgerDrawerHeaderView> for BurgerDrawerHeaderModel {
    fn from(view: &BurgerDrawerHeaderView) -> Self {
        let BurgerDrawerHeaderView { click_handler } = view.clone();
        Self { click_handler }
    }
}

impl Layer for BurgerDrawerHeaderModel {
    type Layer = PresentationLayer;
}

impl Model for BurgerDrawerHeaderModel {
    type View = BurgerDrawerHeaderView;
}
