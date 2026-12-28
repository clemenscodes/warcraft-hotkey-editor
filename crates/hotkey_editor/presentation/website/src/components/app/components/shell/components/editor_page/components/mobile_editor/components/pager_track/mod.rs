pub mod components;
mod model;
mod view;

pub use view::PagerTrackView;
mod style;

use components::pager_page::PagerPage;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::PagerTrackModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn PagerTrack(props: PagerTrackView) -> Element {
    let model = PagerTrackModel::from(&props);
    let pages = model.pages;
    rsx! {
        div {
            class: CLASS,
            for page in pages {
                PagerPage {
                    key: "{page.unit_identities.first().map(|unit_identity| unit_identity.to_string()).unwrap_or_default()}",
                    unit_identities: page.unit_identities.clone(),
                }
            }
        }
    }
}

assert_component!(PagerTrack);
