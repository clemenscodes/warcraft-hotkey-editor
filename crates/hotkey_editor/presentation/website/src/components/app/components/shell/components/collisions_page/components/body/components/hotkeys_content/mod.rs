mod model;
mod view;

pub use view::HotkeysContentView;
mod style;

use crate::components::app::components::shell::components::collisions_page::components::body::components::details::hotkey_unit_detail::HotkeyUnitDetail;
use crate::components::app::components::shell::components::collisions_page::components::body::components::sidebars::unit_cards_sidebar::UnitCardsSidebar;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::HotkeysContentModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn HotkeysContent(props: HotkeysContentView) -> Element {
    let model = HotkeysContentModel::from(&props);
    let sidebar_units = model.units.clone();
    let detail_units = model.units;
    rsx! {
        div {
            class: CLASS,
            UnitCardsSidebar {
                units: sidebar_units,
            }
            HotkeyUnitDetail {
                units: detail_units,
            }
        }
    }
}

assert_component!(HotkeysContent);
