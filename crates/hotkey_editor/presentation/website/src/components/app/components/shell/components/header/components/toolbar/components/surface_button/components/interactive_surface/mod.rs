mod model;
mod view;

pub use view::InteractiveSurfaceView;
mod style;

use crate::components::app::components::shell::components::header::components::toolbar::components::button_icon::ButtonIcon;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::InteractiveSurfaceModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn InteractiveSurface(props: InteractiveSurfaceView) -> Element {
    let model = InteractiveSurfaceModel::from(&props);
    let icon = model.icon;
    rsx! {
        button {
            class: CLASS,
            r#type: "button",
            aria_label: model.accessible_label,
            aria_haspopup: model.popup_kind,
            aria_expanded: model.expansion_state,
            aria_pressed: model.press_state,
            disabled: model.lock_state,
            onclick: model.click_handler,
            ButtonIcon {
                icon,
            }
        }
    }
}

assert_component!(InteractiveSurface);
