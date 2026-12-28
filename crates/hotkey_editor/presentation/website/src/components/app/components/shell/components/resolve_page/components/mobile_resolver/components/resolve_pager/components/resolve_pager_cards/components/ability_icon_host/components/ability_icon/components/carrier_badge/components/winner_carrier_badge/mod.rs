mod model;
mod view;

pub use view::WinnerCarrierBadgeView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::WinnerCarrierBadgeModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn WinnerCarrierBadge(props: WinnerCarrierBadgeView) -> Element {
    let model = WinnerCarrierBadgeModel::from(&props);
    let count = model.count;
    rsx! {
        span {
            class: CLASS,
            "{count}"
        }
    }
}

assert_component!(WinnerCarrierBadge);
