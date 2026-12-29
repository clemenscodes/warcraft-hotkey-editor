pub mod components;
mod data;
mod presentation;
mod style;

use crate::services::editor::model::use_editor_model;
use components::credit_line::CreditLine;
use components::disclaimer_text::DisclaimerText;
use components::footer_scroll_tuck::FooterScrollTuck;
use components::separator_dot::SeparatorDot;
use components::source_link::SourceLink;
use components::supported_warcraft_version::SupportedWarcraftVersion;
use dioxus::prelude::ReadableExt;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use domain_driven_design_application::query::SynchronousQueryHandler;
use hotkey_editor_application::game::query::VersionQuery;
use presentation::use_footer_scroll_departure;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn Footer() -> Element {
    let scroll_departure = use_footer_scroll_departure();
    let credit = data::CREDIT;
    let leading_text = credit.leading_text;
    let tail = credit.tail;
    let heart = credit.heart;
    let game_guide = use_editor_model().read().game_guide();
    let version = game_guide.resolve_query(VersionQuery);
    rsx! {
        footer {
            class: CLASS,
            CreditLine {
                leading_text,
                tail,
                heart,
            }
            for (index, link) in data::LINKS.iter().enumerate() {
                if index > 0 {
                    SeparatorDot {}
                }
                SourceLink {
                    label: link.label,
                    address: link.address,
                    icon: link.icon,
                }
            }
            SeparatorDot {}
            SupportedWarcraftVersion {
                label: data::VERSION_LABEL,
                version,
            }
            DisclaimerText {
                text: data::DISCLAIMER,
            }
            if scroll_departure {
                FooterScrollTuck {}
            }
        }
    }
}

assert_component!(Footer);
