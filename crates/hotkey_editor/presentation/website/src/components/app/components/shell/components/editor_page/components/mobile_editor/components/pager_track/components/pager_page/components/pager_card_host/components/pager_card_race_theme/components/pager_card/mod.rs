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
pub fn PagerCard(props: PagerCardView) -> Element {
    let model = PagerCardModel::from(&props);
    let presentation = use_pager_card(&model);
    let PagerCardPresentation {
        icon_address,
        name,
        unit_identity,
        command_card_slots,
        build_menu_slots,
        uprooted_menu_slots,
        research_menu_slots,
        grid_count,
        active_grid_index,
        scroll_handler,
        override_target,
    } = presentation;
    rsx! {
        div {
            class: CLASS,
            PagerCardHeader {
                icon_address,
                name,
                unit_identity,
            }
            CommandGrids {
                unit_identity,
                command_card_slots,
                build_menu_slots,
                uprooted_menu_slots,
                research_menu_slots,
                scroll_handler,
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
