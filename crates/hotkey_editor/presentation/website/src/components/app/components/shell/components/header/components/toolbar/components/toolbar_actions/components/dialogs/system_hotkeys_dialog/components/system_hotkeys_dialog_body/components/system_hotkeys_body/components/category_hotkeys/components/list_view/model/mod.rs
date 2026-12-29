use super::view::ListViewView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::system_hotkey::SystemHotkeyCategory;

#[derive(Clone, PartialEq)]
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
