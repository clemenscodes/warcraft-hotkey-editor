pub mod components;
mod model;
mod view;

pub use view::TemplatePagerTrackView;
mod style;

use components::template_pager_card_host::TemplatePagerCardHost;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::TemplatePagerTrackModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn TemplatePagerTrack(props: TemplatePagerTrackView) -> Element {
    let model = TemplatePagerTrackModel::from(&props);
    let cards = model.cards;
    rsx! {
        div {
            class: CLASS,
            for card in cards {
                TemplatePagerCardHost {
                    key: "{card.name}",
                    name: card.name.clone(),
                    description: card.description.clone(),
                    template: card.template.clone(),
                    adoption_handler: card.adoption_handler,
                }
            }
        }
    }
}

assert_component!(TemplatePagerTrack);
