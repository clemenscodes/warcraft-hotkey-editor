pub mod components;
mod model;
mod view;

pub use view::PagerPageView;
mod style;

use components::pager_card_host::PagerCardHost;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::PagerPageModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn PagerPage(props: PagerPageView) -> Element {
    let model = PagerPageModel::from(&props);
    let unit_identities = model.unit_identities;
    rsx! {
        div {
            class: CLASS,
            for unit_identity in unit_identities {
                PagerCardHost {
                    key: "{unit_identity}",
                    unit_identity,
                }
            }
        }
    }
}

assert_component!(PagerPage);
