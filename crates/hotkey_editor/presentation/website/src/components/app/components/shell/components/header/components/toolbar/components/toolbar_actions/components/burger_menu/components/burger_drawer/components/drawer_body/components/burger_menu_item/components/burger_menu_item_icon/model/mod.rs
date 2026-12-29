use super::view::BurgerMenuItemIconView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct BurgerMenuItemIconModel {
    pub graphic: &'static str,
}

impl From<&BurgerMenuItemIconView> for BurgerMenuItemIconModel {
    fn from(view: &BurgerMenuItemIconView) -> Self {
        let BurgerMenuItemIconView { graphic } = view.clone();
        Self { graphic }
    }
}

impl Layer for BurgerMenuItemIconModel {
    type Layer = PresentationLayer;
}

impl Model for BurgerMenuItemIconModel {
    type View = BurgerMenuItemIconView;
}
