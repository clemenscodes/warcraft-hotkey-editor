pub mod components;
mod model;
mod presentation;
mod view;

pub use view::PagerCardView;
mod style;

use crate::components::app::components::shell::components::editor_page::components::hotkey_override_section::HotkeyOverrideSection;
use crate::components::app::components::shell::components::editor_page::components::command_grids::CommandGrids;
use crate::components::app::components::shell::components::carousel_dots::CarouselDots;
use components::pager_card_header::PagerCardHeader;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::PagerCardModel;
use presentation::{PagerCardPresentation, use_pager_card};
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn PagerCard(props: PagerCardModel) -> Element {
    let presentation = use_pager_card(&props);
    let PagerCardPresentation {
        icon_url,
        name,
        unit_id,
        command_card_slots,
        build_menu_slots,
        uprooted_menu_slots,
        research_menu_slots,
        grid_count,
        active_grid_index,
        onscroll,
        override_target,
    } = presentation;
    rsx! {
        div {
            class: CLASS,
            PagerCardHeader {
                icon_url,
                name,
                unit_id,
            }
            CommandGrids {
                unit_id,
                command_card_slots,
                build_menu_slots,
                uprooted_menu_slots,
                research_menu_slots,
                onscroll,
            }
            CarouselDots {
                grid_count,
                active_grid_index,
            }
            HotkeyOverrideSection {
                override_target,
            }
        }
    }
}

assert_component!(PagerCard);
