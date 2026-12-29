use super::view::BurgerDrawerTitleView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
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
