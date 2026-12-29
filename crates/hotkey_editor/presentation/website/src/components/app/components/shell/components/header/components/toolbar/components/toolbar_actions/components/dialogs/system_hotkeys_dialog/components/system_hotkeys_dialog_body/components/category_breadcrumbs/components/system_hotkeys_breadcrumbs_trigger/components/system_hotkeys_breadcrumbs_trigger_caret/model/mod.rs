use super::view::SystemHotkeysBreadcrumbsTriggerCaretView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;

#[derive(Clone, PartialEq)]
pub struct SystemHotkeysBreadcrumbsTriggerCaretModel {
    pub open_state: bool,
}

impl From<&SystemHotkeysBreadcrumbsTriggerCaretView> for SystemHotkeysBreadcrumbsTriggerCaretModel {
    fn from(view: &SystemHotkeysBreadcrumbsTriggerCaretView) -> Self {
        let SystemHotkeysBreadcrumbsTriggerCaretView { open_state } = view.clone();
        Self { open_state }
    }
}

impl Layer for SystemHotkeysBreadcrumbsTriggerCaretModel {
    type Layer = PresentationLayer;
}

impl Model for SystemHotkeysBreadcrumbsTriggerCaretModel {
    type View = SystemHotkeysBreadcrumbsTriggerCaretView;
}
