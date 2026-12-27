use super::view::ListViewView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use warcraft_core_hotkey::SystemHotkeyCategory;

#[derive(Props, Clone, PartialEq)]
pub struct ListViewModel {
    pub category: SystemHotkeyCategory,
}

impl From<&ListViewView> for ListViewModel {
    fn from(view: &ListViewView) -> Self {
        let ListViewView { category } = view.clone();
        Self { category }
    }
}

impl Layer for ListViewModel {
    type Layer = PresentationLayer;
}

impl Model for ListViewModel {
    type View = ListViewView;
}
