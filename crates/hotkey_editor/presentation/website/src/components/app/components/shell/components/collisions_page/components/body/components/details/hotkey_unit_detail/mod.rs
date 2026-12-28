pub mod components;
mod model;
mod view;

pub use view::HotkeyUnitDetailView;

use crate::components::app::components::shell::components::collisions_page::components::body::components::details::detail_card::DetailCard;
use components::hotkey_unit_detail_body::HotkeyUnitDetailBodyView;
use dioxus::prelude::{Element, component, rsx};
use model::HotkeyUnitDetailModel;
use tw_macro::assert_component;

#[component]
pub fn HotkeyUnitDetail(props: HotkeyUnitDetailView) -> Element {
    let model = HotkeyUnitDetailModel::from(&props);
    let units = model.units;
    let body = HotkeyUnitDetailBodyView { units };
    rsx! {
        DetailCard::<HotkeyUnitDetailBodyView> {
            body,
        }
    }
}

assert_component!(HotkeyUnitDetail);
