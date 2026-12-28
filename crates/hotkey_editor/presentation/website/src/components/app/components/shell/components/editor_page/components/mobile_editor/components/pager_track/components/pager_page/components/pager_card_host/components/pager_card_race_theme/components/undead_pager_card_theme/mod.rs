mod model;
mod style;
mod view;

pub use view::UndeadPagerCardThemeView;

use crate::components::app::components::shell::components::editor_page::components::mobile_editor::components::pager_track::components::pager_page::components::pager_card_host::components::pager_card_race_theme::components::pager_card::PagerCard;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::UndeadPagerCardThemeModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn UndeadPagerCardTheme(props: UndeadPagerCardThemeView) -> Element {
    let model = UndeadPagerCardThemeModel::from(&props);
    let unit_identity = model.unit_identity;
    rsx! {
        div {
            class: CLASS,
            PagerCard {
                unit_identity,
            }
        }
    }
}

assert_component!(UndeadPagerCardTheme);
