use super::view::CollisionKindTabView;
use dioxus::prelude::{EventHandler, MouseEvent};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct CollisionKindTabModel {
    pub label: String,
    pub count: usize,
    pub activity: bool,
    pub click_handler: EventHandler<MouseEvent>,
}

impl From<&CollisionKindTabView> for CollisionKindTabModel {
    fn from(view: &CollisionKindTabView) -> Self {
        let CollisionKindTabView {
            label,
            count,
            activity,
            click_handler,
        } = view.clone();
        Self {
            label,
            count,
            activity,
            click_handler,
        }
    }
}

impl Layer for CollisionKindTabModel {
    type Layer = PresentationLayer;
}

impl Model for CollisionKindTabModel {
    type View = CollisionKindTabView;
}
