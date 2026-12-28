pub mod components;
mod model;
mod view;

pub use view::SystemHotkeysBreadcrumbsTriggerCaretView;

use components::closed_breadcrumbs_trigger_caret::ClosedBreadcrumbsTriggerCaret;
use components::open_breadcrumbs_trigger_caret::OpenBreadcrumbsTriggerCaret;
use dioxus::prelude::{Element, component, rsx};
use model::SystemHotkeysBreadcrumbsTriggerCaretModel;
use tw_macro::assert_component;

#[component]
pub fn SystemHotkeysBreadcrumbsTriggerCaret(
    props: SystemHotkeysBreadcrumbsTriggerCaretView,
) -> Element {
    let model = SystemHotkeysBreadcrumbsTriggerCaretModel::from(&props);
    if model.open_state {
        rsx! {
            OpenBreadcrumbsTriggerCaret {}
        }
    } else {
        rsx! {
            ClosedBreadcrumbsTriggerCaret {}
        }
    }
}

assert_component!(SystemHotkeysBreadcrumbsTriggerCaret);
